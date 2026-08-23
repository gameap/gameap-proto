# gameap-proto

Multi-language protobuf builds for the [GameAP](https://github.com/gameap/gameap) panel
and its WASM plugin system.

The `.proto` sources live in the panel repository (`gameap/gameap`, dirs `pkg/proto`,
`pkg/plugin/proto`, `pkg/plugin/sdk`). This repository keeps a **byte-identical mirror**
of them under [`proto/`](proto) and builds message types and SDKs for languages other
than Go, so plugins can be written in Rust today — and in more WASM-friendly languages
over time.

| Package | Registry | Contents |
|---|---|---|
| [`gameap-proto`](rust/gameap-proto) | crates.io | Rust message types (prost) |
| [`gameap-plugin-sdk`](rust/gameap-plugin-sdk) | crates.io | Rust plugin SDK: ABI glue, `Plugin` trait, `register_plugin!`, typed host-service clients |
| [`@gameap/proto`](js) | npm | TypeScript message types (protobuf-es v2) |
| [`@gameap/proto-as`](assemblyscript) | npm | AssemblyScript message types (as-proto) |

Language status:

- **Go** — first-class in [gameap/gameap](https://github.com/gameap/gameap) itself
  (`pkg/plugin/sdk`), not generated here.
- **Rust** — full plugin SDK + [working example](rust/examples/server-logger), verified
  against the ABI by an [e2e test](test/e2e) on wazero.
- **AssemblyScript** — message types; write the ABI glue by hand following the
  [server-logger-as example](https://github.com/gameap/plugin-examples).
- **JavaScript/TypeScript** — message types only. There is currently no way to compile
  plain JS to a WASM module with the exports the panel requires (Javy is stdio-based);
  the package is groundwork for a future JS runner and for Node tooling.
- **PHP** — not supported: no production PHP→WASM-guest toolchain exists.

The binary contract every plugin must implement is documented in
[`docs/abi.md`](docs/abi.md).

## Writing a plugin in Rust

```toml
# Cargo.toml
[lib]
crate-type = ["cdylib"]

[dependencies]
gameap-plugin-sdk = "0.1"
```

```rust
use gameap_plugin_sdk::proto::gameap::plugin as pb;
use gameap_plugin_sdk::{host, register_plugin, Plugin, PluginError};

#[derive(Default)]
struct MyPlugin;

impl Plugin for MyPlugin {
    fn get_info(&mut self, _req: pb::GetInfoRequest) -> Result<pb::PluginInfo, PluginError> {
        Ok(pb::PluginInfo {
            id: "my-plugin".into(),
            name: "My Plugin".into(),
            version: "0.1.0".into(),
            api_version: "1".into(),
            ..Default::default()
        })
    }

    fn get_subscribed_events(
        &mut self,
        _req: pb::GetSubscribedEventsRequest,
    ) -> Result<pb::GetSubscribedEventsResponse, PluginError> {
        Ok(pb::GetSubscribedEventsResponse {
            events: vec![pb::EventType::ServerPostStart as i32],
        })
    }

    fn handle_event(&mut self, event: pb::Event) -> Result<pb::EventResult, PluginError> {
        host::log::info(format!("event {:?}", event.r#type()));
        Ok(pb::EventResult { handled: true, ..Default::default() })
    }
}

register_plugin!(MyPlugin);
```

```sh
rustup target add wasm32-wasip1
cargo build --target wasm32-wasip1 --release
cp target/wasm32-wasip1/release/my_plugin.wasm <panel>/plugins/
```

Only `get_info` is required — every other `Plugin` method has a sensible default. Host
services (logging, cache, storage, HTTP, server control, …) are available as typed
functions under `gameap_plugin_sdk::host::*`; see the
[example plugin](rust/examples/server-logger/src/lib.rs).

A plugin may declare `PluginInfo.config_schema` (a JSON Schema subset) so the panel
renders a configuration form and validates what operators save; the effective values
reach `initialize` as `InitializeRequest.config` and can be re-read at any time with
`host::host::get_config`. `host::host::get_grants`, `get_host_info` and
`report_status` (self-reported health shown in the admin UI) live in the same module;
see [`docs/abi.md`](docs/abi.md) for what older panels do with each of these.

Naming notes for prost-generated types: `HTTP` prefixes become `Http*`
(`HttpRequest`), reserved field names get raw identifiers (`event.r#type`), and enum
variants drop their prefix (`EVENT_TYPE_SERVER_POST_START` →
`EventType::ServerPostStart`).

## Using the message types

TypeScript ([protobuf-es v2](https://github.com/bufbuild/protobuf-es)):

```ts
import { create, toBinary } from "@bufbuild/protobuf";
import { ServerSchema } from "@gameap/proto/proto/server_pb.js";

const server = create(ServerSchema, { id: 42n, name: "My server" });
const bytes = toBinary(ServerSchema, server);
```

AssemblyScript ([as-proto](https://github.com/piotr-oles/as-proto)):

```ts
import { Protobuf } from "as-proto/assembly";
import { Server } from "@gameap/proto-as/assembly/proto/gameap/Server";

const server = Protobuf.decode<Server>(bytes, Server.decode);
```

Note: as-proto ignores `optional` field presence and has no special well-known-type
support (Timestamp/Duration/Any are generated as plain messages, wire-compatible).
Prefer it for event/read paths rather than presence-sensitive writes.

Message fields are only ever added (never renumbered), so a plugin built
against an older proto keeps working. The reverse is a compile-time matter:
Rust code that builds a message with an exhaustive struct literal (for
example `pb::HttpResponse { status_code, headers, body }`) stops compiling when
the SDK gains a field such as `HttpResponse.file` — write `..Default::default()`
as the SDK and the examples do, and the upgrade is a no-op.

## Development

Everything generated is committed; consumers never need protoc.

```sh
make sync       # mirror .proto files from ../gameap-api (or GAMEAP_API_DIR)
make generate   # regenerate all languages (buf + remote plugins + as-proto-gen)
make lint       # buf lint
make build      # cargo build + tsc + asc check
make test       # Rust unit tests
make e2e        # build the example plugin and verify the ABI under a wazero mini-host
```

The buf CLI is pinned in the Makefile and run via `go run`, so Go is the only
prerequisite for generation (plus Node for the as-proto-gen plugin, Rust for the
crates). `proto/` is never edited by hand — fix things upstream in gameap-api and
re-sync; CI enforces both the mirror freshness and the generated-code freshness.

### Manual end-to-end check against a real panel

```sh
make example
cp rust/target/wasm32-wasip1/release/server_logger.wasm <gameap-api>/plugins/
# restart the panel, then start/stop a game server and watch the panel log
# for "[Rust Plugin] SERVER_POST_..." lines; the plugin also appears in the admin UI
```

## Releasing

One version for everything, driven by `rust/Cargo.toml [workspace.package]`:

```sh
scripts/set-version.sh 0.2.0   # updates Cargo.toml + both package.json files
git commit -am "release 0.2.0" && git tag v0.2.0 && git push --tags
```

The `v*` tag triggers [release.yml](.github/workflows/release.yml): version check,
`cargo publish --workspace` (crates.io), `npm publish` for both packages, and a GitHub
release with the example `.wasm` attached. Publishing requires the
`CARGO_REGISTRY_TOKEN` and `NPM_TOKEN` repository secrets; jobs are skipped with a
warning when they are absent.

## License

[MIT](LICENSE), same as GameAP.
