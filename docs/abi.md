# GameAP Plugin WASM ABI

This document specifies the binary contract between the GameAP panel (the *host*,
[`pkg/plugin`](https://github.com/gameap/gameap/tree/main/pkg/plugin) running on
[wazero](https://github.com/tetratelabs/wazero)) and a plugin (the *guest*, a WebAssembly
module). Any language that can produce a WASI `wasip1` module with custom exports can
implement it. The reference host implementation is `pkg/plugin/wrapper.go` and
`pkg/plugin/manager.go` in the `gameap/gameap` repository; the ABI originates from
[knqyf263/go-plugin](https://github.com/knqyf263/go-plugin) v0.9.0.

All messages cross the boundary as standard protobuf wire format
(the Go side uses vtprotobuf, which is wire-compatible). The schemas live in
[`proto/`](../proto) in this repository: `gameap.plugin.PluginService` defines what the
guest implements, `gameap.plugin.sdk.*` defines the host services the guest may call back.

## Module requirements

- Target: `wasm32-wasip1` (WASI preview 1), compiled as a **reactor** (a module that stays
  alive after initialization), not a command.
- The host instantiates each plugin in its own wazero runtime with
  `WithStartFunctions("_initialize", "_start")` — missing start functions are skipped —
  stdout/stderr discarded, no filesystem, wall-clock available.
- Host modules provided to every plugin: `wasi_snapshot_preview1`, `env`
  (`abort`, `console.log` — AssemblyScript support; other languages don't need it),
  and one `gameap-<name>` module per host service (see below).

## Required guest exports

| Export | Signature | Purpose |
|---|---|---|
| `plugin_service_api_version` | `() -> u64` | Must return `1`. Checked before anything else. |
| `plugin_service_get_info` | `(ptr: u32, size: u32) -> u64` | `GetInfoRequest -> PluginInfo` |
| `plugin_service_initialize` | `(u32, u32) -> u64` | `InitializeRequest -> InitializeResponse` |
| `plugin_service_shutdown` | `(u32, u32) -> u64` | `ShutdownRequest -> ShutdownResponse` |
| `plugin_service_handle_event` | `(u32, u32) -> u64` | `Event -> EventResult` |
| `plugin_service_get_subscribed_events` | `(u32, u32) -> u64` | `GetSubscribedEventsRequest -> GetSubscribedEventsResponse` |
| `plugin_service_get_http_routes` | `(u32, u32) -> u64` | `GetHTTPRoutesRequest -> GetHTTPRoutesResponse` |
| `plugin_service_handle_http_request` | `(u32, u32) -> u64` | `HTTPRequest -> HTTPResponse` |
| `plugin_service_get_frontend_bundle` * | `(u32, u32) -> u64` | `GetFrontendBundleRequest -> GetFrontendBundleResponse` |
| `plugin_service_get_server_abilities` * | `(u32, u32) -> u64` | `GetServerAbilitiesRequest -> GetServerAbilitiesResponse` |
| `malloc` | `(size: u32) -> u32` | Allocate guest memory for the host. `size` never 0. |
| `free` | `(ptr: u32) -> ()` | Free memory previously returned by `malloc`. **No size argument** — the allocator must recover the allocation size from the pointer alone (e.g. a size-prefix header). |

\* — the host tolerates the absence of `get_frontend_bundle` and `get_server_abilities`,
but SDKs should export all of them.

### Optional guest exports

A plugin may export handlers for the callback services of the SDK modules it
uses. The host detects support by the presence of the export and never delivers
those events into a plugin without it, so a module that does not need them
simply omits them.

| Export | Signature | Purpose |
|---|---|---|
| `scheduled_task_handler_handle_scheduled_task` | `(u32, u32) -> u64` | `HandleScheduledTaskRequest -> HandleScheduledTaskResponse` (`gameap-scheduler`) |
| `archive_events_handler_handle_archive_progress` | `(u32, u32) -> u64` | `HandleArchiveProgressRequest -> HandleArchiveProgressResponse` (`gameap-nodefs`) |
| `archive_events_handler_handle_archive_completed` | `(u32, u32) -> u64` | `HandleArchiveCompletedRequest -> HandleArchiveCompletedResponse` (`gameap-nodefs`) |
| `ssh_exec_events_handler_handle_exec_completed` | `(u32, u32) -> u64` | `HandleExecCompletedRequest -> HandleExecCompletedResponse` (`gameap-ssh`) |

Each callback service also exports `<service>_api_version` returning `1`.

## Calling convention

Every call passes one protobuf message in and one out.

**Packed return value**: `u64 = (ptr << 32) | size`. `ptr`/`size` refer to guest linear
memory. A return of `0` is a valid empty response (a message that encodes to zero bytes).

**Host → guest** (the host invokes a `plugin_service_*` export):

1. Host encodes the request. If it encodes to 0 bytes, the call is made as `(0, 0)` and
   no allocation happens. Otherwise the host calls guest `malloc(len)`, writes the bytes,
   and calls the export with `(ptr, len)`.
2. Guest decodes the request **without taking ownership** — the host frees the request
   buffer with guest `free(ptr)` after the call returns.
3. Guest allocates the response buffer via its own `malloc`, copies the encoded response
   into it, and returns the packed `u64`. Ownership transfers to the host: **the host
   frees the response buffer** with guest `free(ptr)`.
4. **Error convention (guest → host only)**: to report an error, return a buffer holding
   the UTF-8 error string with bit 31 set in the size word:
   `(ptr << 32) | len | (1 << 31)`. The host raises it as a Go error. This caps any
   single payload at 2 GiB; the host shares the same limit.

**Guest → host** (the guest calls a `gameap-<module>` import):

1. Guest encodes the request into any readable region of its memory (a plain buffer is
   fine — the host only reads it) and calls the import with `(ptr, len)`. The guest keeps
   ownership of that buffer.
2. The host writes the response into guest memory **via guest `malloc`** and returns the
   packed `u64`, or `0` for an empty response. **The guest owns the response buffer** and
   should `free` it after decoding. (Both the Go and Rust SDKs free it after decoding.)
3. Host functions **never** use bit 31. A host-side implementation failure panics on the
   host, which surfaces as a wasm trap failing the entire guest call. Recoverable/domain
   failures are carried inside the response messages themselves (`success`,
   `optional string error`, `bool found`, …). Guests should still treat an unexpected
   bit 31 defensively as an error.

The host serializes all calls into one plugin instance behind a mutex — a guest never
sees concurrent calls and may keep its state in a single-threaded cell.

## Host modules and functions

Import module `gameap-<name>`, function names are `snake_case` of the RPC name, all with
signature `(ptr: u32, size: u32) -> u64`:

| Module | Functions |
|---|---|
| `gameap-authz` | `can`, `can_one_of`, `can_for_entity`, `can_any_for_entity`, `get_user_roles` |
| `gameap-log` | `log` |
| `gameap-cache` | `get`, `set`, `delete` |
| `gameap-crypto` | `random_uint64`, `random_string`, `argon2_hash`, `argon2_verify` |
| `gameap-http` | `fetch` |
| `gameap-storage` | `get`, `set`, `delete`, `list` |
| `gameap-secrets` | `get`, `set`, `delete`, `list_keys` |
| `gameap-host` | `get_grants`, `get_host_info` (open to every plugin; panels newer than 4.4.2). `get_config` and `report_status` are declared here but are **not on every panel that has the module** — an import the host does not export makes the whole module fail to load, so call them only against a panel known to provide them. |
| `gameap-servercontrol` | `start_server`, `stop_server`, `restart_server`, `update_server`, `install_server`, `reinstall_server` |
| `gameap-servers` | `find_servers`, `get_server`, `save_server`, `delete_server` |
| `gameap-users` | `find_users`, `get_user` |
| `gameap-nodes` | `find_nodes`, `get_node`, `update_node`, `delete_node`, `create_setup_key`, `get_setup_key`, `revoke_setup_key` |
| `gameap-games` | `find_games`, `get_game` |
| `gameap-gamemods` | `find_game_mods`, `get_game_mod` |
| `gameap-daemontasks` | `find_daemon_tasks`, `create_daemon_task` |
| `gameap-serversettings` | `find_server_settings`, `save_server_setting` |
| `gameap-nodefs` | `read_dir`, `mk_dir`, `copy`, `move`, `download`, `upload`, `remove`, `get_file_info`, `chmod`, `hash`, `create_archive`, `extract_archive`, `start_create_archive`, `start_extract_archive`, `cancel_archive`, `get_archive_operation` (the last seven on panels newer than 4.4.2). Reads need `files_read`, writes and archiving need `files`. `upload` carries the whole file in one message and is capped by `PLUGIN_NODEFS_MAX_INLINE` (32 MiB by default). `download` takes `offset`/`length`: without them the whole file, refused when it exceeds the limit; with them one window at a time, so only the window has to fit, and the answer carries `total_size` for paging. Handing a whole large file to a client is `HTTPResponse.file` instead, which never enters guest memory. |
| `gameap-nodecmd` | `execute_command` |
| `gameap-net` | `send`, `recv`, `close` |
| `gameap-rbac` | see `proto/pkg/plugin/sdk/rbac` |
| `gameap-scheduler` | `add_task`, `remove_task`, `list_tasks` |
| `gameap-ssh` | `generate_key_pair`, `connect`, `disconnect`, `exec`, `start_exec`, `get_exec_operation`, `cancel_exec`, `write_file`, `read_file` |

Request/response message types for each function are the RPCs of the corresponding
`gameap.plugin.sdk.<name>` service in [`proto/pkg/plugin/sdk/`](../proto/pkg/plugin/sdk).

## Lifecycle

1. Host instantiates the module (running `_initialize` if present) and calls
   `plugin_service_api_version`; a value other than `1` rejects the plugin.
2. `get_info` → `initialize` → `get_subscribed_events` / `get_http_routes` /
   `get_server_abilities` / `get_frontend_bundle` as needed.
   `PluginInfo.config_schema` (panels newer than 4.4.2) declares the keys of
   `InitializeRequest.config`: the panel validates what operators save, renders a
   form for it and overlays the schema defaults on the map `initialize` receives
   (every value arrives as a string; `format: "secret"` values are stored encrypted
   and decrypted here). Older panels ignore the field and pass only the stored
   keys, so a plugin must still fall back to its defaults itself.
3. `handle_event` for each subscribed event; `handle_http_request` for plugin routes.
   `Event.context.plugin_id` names the receiving plugin. Event values 130 and above
   (`SERVER_SETTINGS_CHANGED`, `USER_*`, `DAEMON_TASK_STARTED`, `NODE_*`,
   `PLUGIN_*`; payloads `user_event`, `node_event`, `server_settings_event`,
   `plugin_event`) exist on panels newer than 4.4.2 only — an older panel ignores
   unknown subscriptions and never raises them. `USER_PRE_DELETE` and
   `NODE_PRE_DELETE` are cancellable like the `SERVER_PRE_*` events.
   A response with `HTTPResponse.file` set (panels newer than 4.4.2; requires the
   plugin's `files_read` grant, which `files` includes, and an authenticated
   client whatever the route's `requires_auth` says) makes the panel stream that
   node file to the client instead of `body`; older panels ignore the field and
   send an empty body. The transfer runs after the guest call returns, so neither
   the call deadline nor the plugin's call gate bounds the file size. The panel
   owns `Content-Disposition` (always an attachment) and re-parses `Content-Type`;
   of the plugin's headers only `Content-Type`, `Content-Language`,
   `Cache-Control`, `Expires`, `Pragma`, `Last-Modified`, `ETag`, `Vary` and
   `X-Plugin*` reach the client. `..` path segments are refused and the path is
   subject to the operator's node path policy. `Content-Length` is the length the
   stat reported and the copy is bounded by it, so a file that changed underneath
   fails the response rather than quietly disagreeing with its header. A single
   `Range` is served (`Accept-Ranges: bytes`) — `206` with `Content-Range`, `416`
   past the end — so an interrupted download resumes; a multi-range header is
   ignored, and a range is not applied when the plugin named its own status.
4. `shutdown` on unload.
