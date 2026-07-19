// Package e2e verifies the Rust example plugin against the GameAP plugin ABI using a
// minimal wazero host that replicates the panel's protocol (pkg/plugin/wrapper.go in
// gameap/gameap): packed (ptr<<32)|size values, the bit-31 error convention, and the
// buffer ownership rules (the host frees the request and response buffers of guest
// calls via the guest's `free`; host-written responses go through the guest's `malloc`).
//
// The wire payloads are hand-built with protowire so the test depends on neither
// gameap-api nor generated code.
package e2e

import (
	"context"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/tetratelabs/wazero"
	"github.com/tetratelabs/wazero/api"
	"github.com/tetratelabs/wazero/imports/wasi_snapshot_preview1"
	"google.golang.org/protobuf/encoding/protowire"
)

const errBit = uint32(1) << 31

const wasmRelPath = "../../rust/target/wasm32-wasip1/release/server_logger.wasm"

// logEntry is one record captured by the fake gameap-log host module.
type logEntry struct {
	level   string
	message string
}

type fakeLog struct {
	entries []logEntry
}

// logFn implements the gameap-log/log host function. It parses the incoming LogRequest
// and answers with a non-empty payload (a single unknown field) written into guest
// memory via the guest's malloc — exercising the guest-owns-and-frees-response path.
func (f *fakeLog) logFn(ctx context.Context, mod api.Module, stack []uint64) {
	ptr, size := uint32(stack[0]), uint32(stack[1])
	if size > 0 {
		data, ok := mod.Memory().Read(ptr, size)
		if !ok {
			panic(fmt.Sprintf("gameap-log: cannot read request at %d+%d", ptr, size))
		}
		level, message := parseLogRequest(data)
		f.entries = append(f.entries, logEntry{level: level, message: message})
	}
	response := protowire.AppendVarint(protowire.AppendTag(nil, 99, protowire.VarintType), 1)
	stack[0] = writeToGuest(ctx, mod, response)
}

// writeToGuest copies data into guest memory via the guest's own malloc and returns the
// packed value, exactly like the panel's generated host libraries do.
func writeToGuest(ctx context.Context, mod api.Module, data []byte) uint64 {
	results, err := mod.ExportedFunction("malloc").Call(ctx, uint64(len(data)))
	if err != nil {
		panic(fmt.Sprintf("guest malloc failed: %v", err))
	}
	ptr := uint32(results[0])
	if !mod.Memory().Write(ptr, data) {
		panic(fmt.Sprintf("cannot write %d bytes at %d", len(data), ptr))
	}
	return uint64(ptr)<<32 | uint64(len(data))
}

type pluginHost struct {
	mod  api.Module
	logs *fakeLog
}

func newPluginHost(t *testing.T) (*pluginHost, func()) {
	t.Helper()

	wasmPath := filepath.Clean(wasmRelPath)
	wasmBytes, err := os.ReadFile(wasmPath)
	if err != nil {
		t.Fatalf("cannot read %s (build it first: make example): %v", wasmPath, err)
	}

	ctx := context.Background()
	runtime := wazero.NewRuntime(ctx)
	cleanup := func() { _ = runtime.Close(ctx) }

	wasi_snapshot_preview1.MustInstantiate(ctx, runtime)

	logs := &fakeLog{}
	_, err = runtime.NewHostModuleBuilder("gameap-log").
		NewFunctionBuilder().
		WithGoModuleFunction(
			api.GoModuleFunc(logs.logFn),
			[]api.ValueType{api.ValueTypeI32, api.ValueTypeI32},
			[]api.ValueType{api.ValueTypeI64},
		).
		Export("log").
		Instantiate(ctx)
	if err != nil {
		cleanup()
		t.Fatalf("cannot instantiate gameap-log: %v", err)
	}

	compiled, err := runtime.CompileModule(ctx, wasmBytes)
	if err != nil {
		cleanup()
		t.Fatalf("cannot compile module: %v", err)
	}

	// Mirror of pkg/plugin/manager.go: reactor start functions, discarded stdio, no FS.
	mod, err := runtime.InstantiateModule(ctx, compiled, wazero.NewModuleConfig().
		WithName("server-logger-rust").
		WithStartFunctions("_initialize", "_start").
		WithSysWalltime())
	if err != nil {
		cleanup()
		t.Fatalf("cannot instantiate module: %v", err)
	}

	return &pluginHost{mod: mod, logs: logs}, cleanup
}

// call invokes one plugin_service_* export following the panel's protocol.
func (h *pluginHost) call(t *testing.T, name string, request []byte) []byte {
	t.Helper()

	ctx := context.Background()
	fn := h.mod.ExportedFunction(name)
	if fn == nil {
		t.Fatalf("export %q not found", name)
	}

	var ptr, size uint64
	if len(request) > 0 {
		results, err := h.mod.ExportedFunction("malloc").Call(ctx, uint64(len(request)))
		if err != nil {
			t.Fatalf("malloc failed: %v", err)
		}
		ptr = results[0]
		if !h.mod.Memory().Write(uint32(ptr), request) {
			t.Fatalf("cannot write request at %d", ptr)
		}
		size = uint64(len(request))
	}

	results, err := fn.Call(ctx, ptr, size)
	if err != nil {
		t.Fatalf("%s trapped: %v", name, err)
	}
	if len(request) > 0 {
		if _, err := h.mod.ExportedFunction("free").Call(ctx, ptr); err != nil {
			t.Fatalf("free(request) trapped: %v", err)
		}
	}

	packed := results[0]
	if packed == 0 {
		return nil
	}
	respPtr, respSize := uint32(packed>>32), uint32(packed)
	if respSize&errBit != 0 {
		message, _ := h.mod.Memory().Read(respPtr, respSize&^errBit)
		h.free(t, respPtr)
		t.Fatalf("%s returned plugin error: %s", name, message)
	}
	data, ok := h.mod.Memory().Read(respPtr, respSize)
	if !ok {
		t.Fatalf("cannot read response at %d+%d", respPtr, respSize)
	}
	response := append([]byte(nil), data...)
	h.free(t, respPtr)
	return response
}

func (h *pluginHost) free(t *testing.T, ptr uint32) {
	t.Helper()
	if _, err := h.mod.ExportedFunction("free").Call(context.Background(), uint64(ptr)); err != nil {
		t.Fatalf("free(response) trapped: %v", err)
	}
}

func TestPluginABI(t *testing.T) {
	host, cleanup := newPluginHost(t)
	defer cleanup()

	t.Run("exports", func(t *testing.T) {
		required := []string{
			"plugin_service_api_version",
			"plugin_service_get_info",
			"plugin_service_initialize",
			"plugin_service_shutdown",
			"plugin_service_handle_event",
			"plugin_service_get_subscribed_events",
			"plugin_service_get_http_routes",
			"plugin_service_handle_http_request",
			"plugin_service_get_frontend_bundle",
			"plugin_service_get_server_abilities",
			"malloc",
			"free",
		}
		for _, name := range required {
			if host.mod.ExportedFunction(name) == nil {
				t.Errorf("missing required export %q", name)
			}
		}
	})

	t.Run("api_version", func(t *testing.T) {
		results, err := host.mod.ExportedFunction("plugin_service_api_version").
			Call(context.Background())
		if err != nil {
			t.Fatalf("api_version trapped: %v", err)
		}
		if results[0] != 1 {
			t.Fatalf("api version = %d, want 1", results[0])
		}
	})

	t.Run("get_info", func(t *testing.T) {
		info := parseStringFields(host.call(t, "plugin_service_get_info", nil))
		if info[1] != "i7bcpgfu5w2e4" {
			t.Errorf("PluginInfo.id = %q, want %q", info[1], "i7bcpgfu5w2e4")
		}
		if info[9] != "1" {
			t.Errorf("PluginInfo.api_version = %q, want %q", info[9], "1")
		}
	})

	t.Run("get_subscribed_events", func(t *testing.T) {
		events := parseVarintList(host.call(t, "plugin_service_get_subscribed_events", nil), 1)
		want := []uint64{101, 103, 105, 107, 109}
		if len(events) != len(want) {
			t.Fatalf("subscribed events = %v, want %v", events, want)
		}
		for i, event := range want {
			if events[i] != event {
				t.Fatalf("subscribed events = %v, want %v", events, want)
			}
		}
	})

	t.Run("initialize", func(t *testing.T) {
		response := host.call(t, "plugin_service_initialize", nil)
		result := parseSubmessage(response, 1)
		if result == nil {
			t.Fatal("InitializeResponse.result is empty")
		}
		if parseBoolField(result, 1) != true {
			t.Fatal("InitializeResponse.result.success = false, want true")
		}
	})

	t.Run("handle_event", func(t *testing.T) {
		before := len(host.logs.entries)
		response := host.call(t, "plugin_service_handle_event", buildServerEvent(101, 42, "Test Server"))
		if parseBoolField(response, 1) != true {
			t.Fatal("EventResult.handled = false, want true")
		}
		entries := host.logs.entries[before:]
		if len(entries) == 0 {
			t.Fatal("no log entries captured by the gameap-log host module")
		}
		last := entries[len(entries)-1]
		if last.level != "info" {
			t.Errorf("log level = %q, want %q", last.level, "info")
		}
		if !strings.Contains(last.message, "SERVER_POST_START") ||
			!strings.Contains(last.message, `"Test Server"`) ||
			!strings.Contains(last.message, "ID: 42") {
			t.Errorf("unexpected log message: %q", last.message)
		}
	})

	t.Run("handle_http_request_default", func(t *testing.T) {
		response := host.call(t, "plugin_service_handle_http_request", nil)
		if status := parseVarintField(response, 1); status != 404 {
			t.Errorf("HTTPResponse.status_code = %d, want 404", status)
		}
	})

	t.Run("shutdown", func(t *testing.T) {
		response := host.call(t, "plugin_service_shutdown", nil)
		result := parseSubmessage(response, 1)
		if result == nil || parseBoolField(result, 1) != true {
			t.Fatal("ShutdownResponse.result.success = false, want true")
		}
	})
}

// TestNoLeaks drives handle_event repeatedly and checks that guest memory stops growing:
// every buffer crossing the boundary (host-freed responses, guest-freed host replies)
// must be returned to the allocator.
func TestNoLeaks(t *testing.T) {
	host, cleanup := newPluginHost(t)
	defer cleanup()

	event := buildServerEvent(101, 42, "Leak Canary")
	for i := 0; i < 500; i++ {
		host.call(t, "plugin_service_handle_event", event)
	}
	host.logs.entries = nil
	warmedUp := host.mod.Memory().Size()

	for i := 0; i < 1500; i++ {
		host.call(t, "plugin_service_handle_event", event)
		if i%500 == 0 {
			host.logs.entries = nil
		}
	}
	final := host.mod.Memory().Size()

	if final != warmedUp {
		t.Fatalf("guest memory grew from %d to %d bytes after warm-up — boundary buffers are leaking",
			warmedUp, final)
	}
}

// --- protowire helpers -----------------------------------------------------------------

// buildServerEvent encodes gameap.plugin.Event{type, server_event:{server:{id, name,
// server_ip:"127.0.0.1", server_port:27015}}}.
func buildServerEvent(eventType int32, serverID uint64, serverName string) []byte {
	server := protowire.AppendVarint(protowire.AppendTag(nil, 1, protowire.VarintType), serverID)
	server = protowire.AppendString(protowire.AppendTag(server, 7, protowire.BytesType), serverName)
	server = protowire.AppendString(protowire.AppendTag(server, 12, protowire.BytesType), "127.0.0.1")
	server = protowire.AppendVarint(protowire.AppendTag(server, 13, protowire.VarintType), 27015)

	payload := protowire.AppendBytes(protowire.AppendTag(nil, 1, protowire.BytesType), server)

	event := protowire.AppendVarint(protowire.AppendTag(nil, 1, protowire.VarintType), uint64(eventType))
	event = protowire.AppendBytes(protowire.AppendTag(event, 10, protowire.BytesType), payload)
	return event
}

// parseLogRequest extracts level (field 1) and message (field 2) from a LogRequest.
func parseLogRequest(data []byte) (level, message string) {
	fields := parseStringFields(data)
	return fields[1], fields[2]
}

// parseStringFields collects every length-delimited field as a string, keyed by number.
func parseStringFields(data []byte) map[protowire.Number]string {
	fields := map[protowire.Number]string{}
	forEachField(data, func(num protowire.Number, typ protowire.Type, value []byte, _ uint64) {
		if typ == protowire.BytesType {
			fields[num] = string(value)
		}
	})
	return fields
}

// parseSubmessage returns the raw bytes of a length-delimited field.
func parseSubmessage(data []byte, target protowire.Number) []byte {
	var sub []byte
	forEachField(data, func(num protowire.Number, typ protowire.Type, value []byte, _ uint64) {
		if num == target && typ == protowire.BytesType {
			sub = value
		}
	})
	return sub
}

// parseVarintField returns the last varint value of the field, or 0.
func parseVarintField(data []byte, target protowire.Number) uint64 {
	var result uint64
	forEachField(data, func(num protowire.Number, typ protowire.Type, _ []byte, varint uint64) {
		if num == target && typ == protowire.VarintType {
			result = varint
		}
	})
	return result
}

func parseBoolField(data []byte, target protowire.Number) bool {
	return parseVarintField(data, target) == 1
}

// parseVarintList reads a repeated varint field, accepting both packed and unpacked
// encodings.
func parseVarintList(data []byte, target protowire.Number) []uint64 {
	var values []uint64
	forEachField(data, func(num protowire.Number, typ protowire.Type, value []byte, varint uint64) {
		if num != target {
			return
		}
		switch typ {
		case protowire.VarintType:
			values = append(values, varint)
		case protowire.BytesType:
			for len(value) > 0 {
				v, n := protowire.ConsumeVarint(value)
				if n < 0 {
					panic("malformed packed varint")
				}
				values = append(values, v)
				value = value[n:]
			}
		}
	})
	return values
}

// forEachField walks all top-level protobuf fields in data.
func forEachField(data []byte, visit func(protowire.Number, protowire.Type, []byte, uint64)) {
	for len(data) > 0 {
		num, typ, n := protowire.ConsumeTag(data)
		if n < 0 {
			panic("malformed tag")
		}
		data = data[n:]
		switch typ {
		case protowire.VarintType:
			value, n := protowire.ConsumeVarint(data)
			if n < 0 {
				panic("malformed varint")
			}
			visit(num, typ, nil, value)
			data = data[n:]
		case protowire.Fixed32Type:
			value, n := protowire.ConsumeFixed32(data)
			if n < 0 {
				panic("malformed fixed32")
			}
			visit(num, typ, nil, uint64(value))
			data = data[n:]
		case protowire.Fixed64Type:
			value, n := protowire.ConsumeFixed64(data)
			if n < 0 {
				panic("malformed fixed64")
			}
			visit(num, typ, nil, value)
			data = data[n:]
		case protowire.BytesType:
			value, n := protowire.ConsumeBytes(data)
			if n < 0 {
				panic("malformed bytes")
			}
			visit(num, typ, value, 0)
			data = data[n:]
		default:
			panic(fmt.Sprintf("unsupported wire type %d", typ))
		}
	}
}
