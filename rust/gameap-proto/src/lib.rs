//! Protobuf message types for the GameAP panel and plugin system.
//!
//! Generated with prost from the proto files mirrored from
//! [`github.com/gameap/gameap`](https://github.com/gameap/gameap). The module tree follows
//! the proto package hierarchy: `gameap`, `gameap::plugin`, `gameap::plugin::sdk::*`.
//!
//! Files under `src/gen/` are produced by `buf generate` — do not edit them by hand.

pub use prost;
pub use prost_types;

#[allow(clippy::all)]
pub mod gameap {
    include!("gen/gameap/gameap.rs");

    pub mod plugin {
        include!("gen/gameap/plugin/gameap.plugin.rs");

        pub mod sdk {
            pub mod authz {
                include!("gen/gameap/plugin/sdk/authz/gameap.plugin.sdk.authz.rs");
            }
            pub mod cache {
                include!("gen/gameap/plugin/sdk/cache/gameap.plugin.sdk.cache.rs");
            }
            pub mod common {
                include!("gen/gameap/plugin/sdk/common/gameap.plugin.sdk.common.rs");
            }
            pub mod crypto {
                include!("gen/gameap/plugin/sdk/crypto/gameap.plugin.sdk.crypto.rs");
            }
            pub mod daemontasks {
                include!("gen/gameap/plugin/sdk/daemontasks/gameap.plugin.sdk.daemontasks.rs");
            }
            pub mod gamemods {
                include!("gen/gameap/plugin/sdk/gamemods/gameap.plugin.sdk.gamemods.rs");
            }
            pub mod games {
                include!("gen/gameap/plugin/sdk/games/gameap.plugin.sdk.games.rs");
            }
            pub mod host {
                include!("gen/gameap/plugin/sdk/host/gameap.plugin.sdk.host.rs");
            }
            pub mod http {
                include!("gen/gameap/plugin/sdk/http/gameap.plugin.sdk.http.rs");
            }
            pub mod log {
                include!("gen/gameap/plugin/sdk/log/gameap.plugin.sdk.log.rs");
            }
            pub mod net {
                include!("gen/gameap/plugin/sdk/net/gameap.plugin.sdk.net.rs");
            }
            pub mod nodecmd {
                include!("gen/gameap/plugin/sdk/nodecmd/gameap.plugin.sdk.nodecmd.rs");
            }
            pub mod nodefs {
                include!("gen/gameap/plugin/sdk/nodefs/gameap.plugin.sdk.nodefs.rs");
            }
            pub mod nodes {
                include!("gen/gameap/plugin/sdk/nodes/gameap.plugin.sdk.nodes.rs");
            }
            pub mod protocol {
                include!("gen/gameap/plugin/sdk/protocol/gameap.plugin.sdk.protocol.rs");
            }
            pub mod rbac {
                include!("gen/gameap/plugin/sdk/rbac/gameap.plugin.sdk.rbac.rs");
            }
            pub mod scheduler {
                include!("gen/gameap/plugin/sdk/scheduler/gameap.plugin.sdk.scheduler.rs");
            }
            pub mod secrets {
                include!("gen/gameap/plugin/sdk/secrets/gameap.plugin.sdk.secrets.rs");
            }
            pub mod servercontrol {
                include!("gen/gameap/plugin/sdk/servercontrol/gameap.plugin.sdk.servercontrol.rs");
            }
            pub mod servers {
                include!("gen/gameap/plugin/sdk/servers/gameap.plugin.sdk.servers.rs");
            }
            pub mod serversettings {
                include!(
                    "gen/gameap/plugin/sdk/serversettings/gameap.plugin.sdk.serversettings.rs"
                );
            }
            pub mod ssh {
                include!("gen/gameap/plugin/sdk/ssh/gameap.plugin.sdk.ssh.rs");
            }
            pub mod storage {
                include!("gen/gameap/plugin/sdk/storage/gameap.plugin.sdk.storage.rs");
            }
            pub mod users {
                include!("gen/gameap/plugin/sdk/users/gameap.plugin.sdk.users.rs");
            }
        }
    }
}
