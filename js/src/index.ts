// Namespaced re-exports of every generated proto module. Deep imports also work:
//   import { Server } from "@gameap/proto/proto/server_pb.js";

// Domain messages (package gameap)
export * as entity from "./gen/pkg/proto/entity_pb.js";
export * as user from "./gen/pkg/proto/user_pb.js";
export * as pat from "./gen/pkg/proto/pat_pb.js";
export * as node from "./gen/pkg/proto/node_pb.js";
export * as game from "./gen/pkg/proto/game_pb.js";
export * as gamemod from "./gen/pkg/proto/gamemod_pb.js";
export * as serversetting from "./gen/pkg/proto/serversetting_pb.js";
export * as daemontask from "./gen/pkg/proto/daemontask_pb.js";
export * as server from "./gen/pkg/proto/server_pb.js";
export * as servertask from "./gen/pkg/proto/servertask_pb.js";
export * as filetransfer from "./gen/pkg/proto/filetransfer_pb.js";
export * as gateway from "./gen/pkg/proto/gateway_pb.js";

// Plugin interface (package gameap.plugin)
export * as plugin from "./gen/pkg/plugin/proto/plugin_pb.js";

// Host SDK services (packages gameap.plugin.sdk.*)
export * as sdkCommon from "./gen/pkg/plugin/sdk/common/common_pb.js";
export * as sdkLog from "./gen/pkg/plugin/sdk/log/log_pb.js";
export * as sdkCache from "./gen/pkg/plugin/sdk/cache/cache_pb.js";
export * as sdkCrypto from "./gen/pkg/plugin/sdk/crypto/crypto_pb.js";
export * as sdkHost from "./gen/pkg/plugin/sdk/host/host_pb.js";
export * as sdkHttp from "./gen/pkg/plugin/sdk/http/http_pb.js";
export * as sdkSecrets from "./gen/pkg/plugin/sdk/secrets/secrets_pb.js";
export * as sdkSsh from "./gen/pkg/plugin/sdk/ssh/ssh_pb.js";
export * as sdkStorage from "./gen/pkg/plugin/sdk/storage/storage_pb.js";
export * as sdkServerControl from "./gen/pkg/plugin/sdk/servercontrol/servercontrol_pb.js";
export * as sdkServers from "./gen/pkg/plugin/sdk/servers/servers_pb.js";
export * as sdkUsers from "./gen/pkg/plugin/sdk/users/users_pb.js";
export * as sdkNodes from "./gen/pkg/plugin/sdk/nodes/nodes_pb.js";
export * as sdkGames from "./gen/pkg/plugin/sdk/games/games_pb.js";
export * as sdkGameMods from "./gen/pkg/plugin/sdk/gamemods/gamemods_pb.js";
export * as sdkDaemonTasks from "./gen/pkg/plugin/sdk/daemontasks/daemontasks_pb.js";
export * as sdkServerSettings from "./gen/pkg/plugin/sdk/serversettings/serversettings_pb.js";
export * as sdkNodeFs from "./gen/pkg/plugin/sdk/nodefs/nodefs_pb.js";
export * as sdkNodeCmd from "./gen/pkg/plugin/sdk/nodecmd/nodecmd_pb.js";
