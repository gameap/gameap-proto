// Package entry point and compile-check barrel.
//
// The re-exports intentionally include the messages that exercise the riskiest as-proto
// codegen paths — well-known types (Timestamp/Duration/Any), Any-valued maps
// (Server/Game metadata), oneofs (Event.payload) — so `npm run check` fails loudly if
// generated code stops compiling. Plugins are free to deep-import any other message
// from `@gameap/proto-as/assembly/proto/...`.

export { Server } from "./proto/gameap/Server";
export { ServerInstalledStatus } from "./proto/gameap/ServerInstalledStatus";
export { Game } from "./proto/gameap/Game";
export { GameMod } from "./proto/gameap/GameMod";
export { User } from "./proto/gameap/User";
export { Node } from "./proto/gameap/Node";
export { DaemonTask } from "./proto/gameap/DaemonTask";

export { Event } from "./proto/gameap/plugin/Event";
export { EventType } from "./proto/gameap/plugin/EventType";
export { EventResult } from "./proto/gameap/plugin/EventResult";
export { PluginInfo } from "./proto/gameap/plugin/PluginInfo";
export { PluginContext } from "./proto/gameap/plugin/PluginContext";
export { InitializeResponse } from "./proto/gameap/plugin/InitializeResponse";
export { ShutdownResponse } from "./proto/gameap/plugin/ShutdownResponse";
export { GetSubscribedEventsResponse } from "./proto/gameap/plugin/GetSubscribedEventsResponse";
export { GetHTTPRoutesResponse } from "./proto/gameap/plugin/GetHTTPRoutesResponse";
export { HTTPRequest } from "./proto/gameap/plugin/HTTPRequest";
export { HTTPResponse } from "./proto/gameap/plugin/HTTPResponse";
export { Result } from "./proto/gameap/plugin/Result";

export { LogRequest } from "./proto/gameap/plugin/sdk/log/LogRequest";
export { LogResponse } from "./proto/gameap/plugin/sdk/log/LogResponse";

export { Timestamp } from "./proto/google/protobuf/Timestamp";
export { Duration } from "./proto/google/protobuf/Duration";
export { Any } from "./proto/google/protobuf/Any";
