/// Registers a [`Plugin`](crate::Plugin) implementation and emits the wasm entry points
/// the GameAP plugin ABI requires: `plugin_service_api_version` and the nine
/// `plugin_service_*` functions. The `malloc`/`free` exports come from the SDK's
/// allocator (see [`abi`](crate::abi)) and land in the final module automatically.
///
/// ```ignore
/// register_plugin!(MyPlugin);                       // MyPlugin: Default
/// register_plugin!(MyPlugin, MyPlugin::new("cfg")); // custom constructor
/// ```
///
/// The instance is created lazily on the first host call. Everything expands inside a
/// `#[cfg(target_arch = "wasm32")]` module, so the plugin crate still compiles natively
/// (e.g. for unit tests) — just without the exports.
#[macro_export]
macro_rules! register_plugin {
    ($ty:ty) => {
        $crate::register_plugin!($ty, <$ty as ::core::default::Default>::default());
    };
    ($ty:ty, $init:expr) => {
        #[cfg(target_arch = "wasm32")]
        mod __gameap_plugin_exports {
            use super::*;

            struct PluginCell(::core::cell::UnsafeCell<::core::option::Option<$ty>>);
            // SAFETY: wasm runs single-threaded and the host serializes plugin calls.
            unsafe impl ::core::marker::Sync for PluginCell {}

            static PLUGIN: PluginCell =
                PluginCell(::core::cell::UnsafeCell::new(::core::option::Option::None));

            fn with_plugin<R>(f: impl ::core::ops::FnOnce(&mut $ty) -> R) -> R {
                // SAFETY: single-threaded and non-reentrant — the host never calls into
                // the plugin while a plugin call is in flight.
                let slot = unsafe { &mut *PLUGIN.0.get() };
                let plugin = slot.get_or_insert_with(|| {
                    ::std::panic::set_hook(::std::boxed::Box::new(|info| {
                        $crate::host::log::error(::std::format!("plugin panic: {info}"));
                    }));
                    $init
                });
                f(plugin)
            }

            // `malloc`/`free` are exported by the SDK's allocator (see `abi`), not here.
            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_api_version() -> u64 {
                1
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_get_info(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::get_info(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_initialize(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::initialize(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_shutdown(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::shutdown(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_handle_event(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::handle_event(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_get_subscribed_events(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::get_subscribed_events(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_get_http_routes(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::get_http_routes(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_handle_http_request(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::handle_http_request(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_get_frontend_bundle(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::get_frontend_bundle(p, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn plugin_service_get_server_abilities(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_plugin(|p| $crate::Plugin::get_server_abilities(p, req))
                })
            }
        }
    };
}

/// Registers a [`ScheduledTaskHandler`](crate::ScheduledTaskHandler) implementation and
/// emits its wasm entry points: `scheduled_task_handler_api_version` and
/// `scheduled_task_handler_handle_scheduled_task`.
///
/// The panel decides whether a plugin supports scheduled tasks by the presence of
/// the latter export, so invoke this macro only when the plugin actually registers
/// tasks through [`host::scheduler`](crate::host::scheduler).
///
/// ```ignore
/// register_scheduled_task_handler!(MyPlugin);                       // MyPlugin: Default
/// register_scheduled_task_handler!(MyPlugin, MyPlugin::new("cfg")); // custom constructor
/// ```
///
/// The handler gets its own lazily created instance, independent of the
/// [`register_plugin!`] one; everything expands inside a `#[cfg(target_arch = "wasm32")]`
/// module, so the plugin crate still compiles natively.
#[macro_export]
macro_rules! register_scheduled_task_handler {
    ($ty:ty) => {
        $crate::register_scheduled_task_handler!($ty, <$ty as ::core::default::Default>::default());
    };
    ($ty:ty, $init:expr) => {
        #[cfg(target_arch = "wasm32")]
        mod __gameap_scheduled_task_handler_exports {
            use super::*;

            struct HandlerCell(::core::cell::UnsafeCell<::core::option::Option<$ty>>);
            // SAFETY: wasm runs single-threaded and the host serializes plugin calls.
            unsafe impl ::core::marker::Sync for HandlerCell {}

            static HANDLER: HandlerCell =
                HandlerCell(::core::cell::UnsafeCell::new(::core::option::Option::None));

            fn with_handler<R>(f: impl ::core::ops::FnOnce(&mut $ty) -> R) -> R {
                // SAFETY: single-threaded and non-reentrant — the host never calls into
                // the plugin while a plugin call is in flight.
                let slot = unsafe { &mut *HANDLER.0.get() };
                let handler = slot.get_or_insert_with(|| {
                    ::std::panic::set_hook(::std::boxed::Box::new(|info| {
                        $crate::host::log::error(::std::format!("plugin panic: {info}"));
                    }));
                    $init
                });
                f(handler)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn scheduled_task_handler_api_version() -> u64 {
                1
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn scheduled_task_handler_handle_scheduled_task(
                ptr: u32,
                size: u32,
            ) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_handler(|h| $crate::ScheduledTaskHandler::handle_scheduled_task(h, req))
                })
            }
        }
    };
}

/// Registers a [`ProtocolService`](crate::ProtocolService) implementation and emits
/// its wasm entry points: `protocol_service_api_version` and the seven
/// `protocol_service_*` functions.
///
/// The panel decides whether a plugin serves RCON/Query protocols by the presence
/// of these exports, so invoke this macro only from plugins that register
/// protocols. Methods not overridden fall back to the
/// [`ProtocolService`](crate::ProtocolService) defaults.
///
/// ```ignore
/// register_protocol_service!(MyPlugin);                       // MyPlugin: Default
/// register_protocol_service!(MyPlugin, MyPlugin::new("cfg")); // custom constructor
/// ```
///
/// The service gets its own lazily created instance, independent of the
/// [`register_plugin!`] one; everything expands inside a `#[cfg(target_arch = "wasm32")]`
/// module, so the plugin crate still compiles natively.
#[macro_export]
macro_rules! register_protocol_service {
    ($ty:ty) => {
        $crate::register_protocol_service!($ty, <$ty as ::core::default::Default>::default());
    };
    ($ty:ty, $init:expr) => {
        #[cfg(target_arch = "wasm32")]
        mod __gameap_protocol_service_exports {
            use super::*;

            struct ServiceCell(::core::cell::UnsafeCell<::core::option::Option<$ty>>);
            // SAFETY: wasm runs single-threaded and the host serializes plugin calls.
            unsafe impl ::core::marker::Sync for ServiceCell {}

            static SERVICE: ServiceCell =
                ServiceCell(::core::cell::UnsafeCell::new(::core::option::Option::None));

            fn with_service<R>(f: impl ::core::ops::FnOnce(&mut $ty) -> R) -> R {
                // SAFETY: single-threaded and non-reentrant — the host never calls into
                // the plugin while a plugin call is in flight.
                let slot = unsafe { &mut *SERVICE.0.get() };
                let service = slot.get_or_insert_with(|| {
                    ::std::panic::set_hook(::std::boxed::Box::new(|info| {
                        $crate::host::log::error(::std::format!("plugin panic: {info}"));
                    }));
                    $init
                });
                f(service)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_api_version() -> u64 {
                1
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_get_rcon_protocols(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::get_rcon_protocols(s, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_get_query_protocols(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::get_query_protocols(s, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_rcon_open(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::rcon_open(s, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_rcon_execute(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::rcon_execute(s, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_rcon_close(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::rcon_close(s, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_query_server(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::query_server(s, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protocol_service_parse_players(ptr: u32, size: u32) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_service(|s| $crate::ProtocolService::parse_players(s, req))
                })
            }
        }
    };
}

/// Registers an [`ArchiveEventsHandler`](crate::ArchiveEventsHandler) implementation
/// and emits its wasm entry points: `archive_events_handler_api_version`,
/// `archive_events_handler_handle_archive_progress` and
/// `archive_events_handler_handle_archive_completed`.
///
/// The panel decides whether a plugin receives archive progress/completion events
/// by the presence of the handler exports, so invoke this macro only from plugins
/// that start archive operations with progress reporting.
///
/// ```ignore
/// register_archive_events_handler!(MyPlugin);                       // MyPlugin: Default
/// register_archive_events_handler!(MyPlugin, MyPlugin::new("cfg")); // custom constructor
/// ```
///
/// The handler gets its own lazily created instance, independent of the
/// [`register_plugin!`] one; everything expands inside a `#[cfg(target_arch = "wasm32")]`
/// module, so the plugin crate still compiles natively.
#[macro_export]
macro_rules! register_archive_events_handler {
    ($ty:ty) => {
        $crate::register_archive_events_handler!($ty, <$ty as ::core::default::Default>::default());
    };
    ($ty:ty, $init:expr) => {
        #[cfg(target_arch = "wasm32")]
        mod __gameap_archive_events_handler_exports {
            use super::*;

            struct HandlerCell(::core::cell::UnsafeCell<::core::option::Option<$ty>>);
            // SAFETY: wasm runs single-threaded and the host serializes plugin calls.
            unsafe impl ::core::marker::Sync for HandlerCell {}

            static HANDLER: HandlerCell =
                HandlerCell(::core::cell::UnsafeCell::new(::core::option::Option::None));

            fn with_handler<R>(f: impl ::core::ops::FnOnce(&mut $ty) -> R) -> R {
                // SAFETY: single-threaded and non-reentrant — the host never calls into
                // the plugin while a plugin call is in flight.
                let slot = unsafe { &mut *HANDLER.0.get() };
                let handler = slot.get_or_insert_with(|| {
                    ::std::panic::set_hook(::std::boxed::Box::new(|info| {
                        $crate::host::log::error(::std::format!("plugin panic: {info}"));
                    }));
                    $init
                });
                f(handler)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn archive_events_handler_api_version() -> u64 {
                1
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn archive_events_handler_handle_archive_progress(
                ptr: u32,
                size: u32,
            ) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_handler(|h| $crate::ArchiveEventsHandler::handle_archive_progress(h, req))
                })
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn archive_events_handler_handle_archive_completed(
                ptr: u32,
                size: u32,
            ) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_handler(|h| $crate::ArchiveEventsHandler::handle_archive_completed(h, req))
                })
            }
        }
    };
}

/// Implements the wasm exports for an [`SSHExecEventsHandler`](crate::SSHExecEventsHandler)
/// and emits its entry points: `ssh_exec_events_handler_api_version` and
/// `ssh_exec_events_handler_handle_exec_completed`.
///
/// The panel decides whether a plugin receives ssh command completions by the
/// presence of the handler export, so invoke this macro only from plugins that
/// start commands they want to be told about.
///
/// ```ignore
/// register_ssh_exec_events_handler!(MyPlugin);                       // MyPlugin: Default
/// register_ssh_exec_events_handler!(MyPlugin, MyPlugin::new("cfg")); // custom constructor
/// ```
///
/// The handler gets its own lazily created instance, independent of the
/// [`register_plugin!`] one; everything expands inside a `#[cfg(target_arch = "wasm32")]`
/// module, so the plugin crate still compiles natively.
#[macro_export]
macro_rules! register_ssh_exec_events_handler {
    ($ty:ty) => {
        $crate::register_ssh_exec_events_handler!(
            $ty,
            <$ty as ::core::default::Default>::default()
        );
    };
    ($ty:ty, $init:expr) => {
        #[cfg(target_arch = "wasm32")]
        mod __gameap_ssh_exec_events_handler_exports {
            use super::*;

            struct HandlerCell(::core::cell::UnsafeCell<::core::option::Option<$ty>>);
            // SAFETY: wasm runs single-threaded and the host serializes plugin calls.
            unsafe impl ::core::marker::Sync for HandlerCell {}

            static HANDLER: HandlerCell =
                HandlerCell(::core::cell::UnsafeCell::new(::core::option::Option::None));

            fn with_handler<R>(f: impl ::core::ops::FnOnce(&mut $ty) -> R) -> R {
                // SAFETY: single-threaded and non-reentrant — the host never calls into
                // the plugin while a plugin call is in flight.
                let slot = unsafe { &mut *HANDLER.0.get() };
                let handler = slot.get_or_insert_with(|| {
                    ::std::panic::set_hook(::std::boxed::Box::new(|info| {
                        $crate::host::log::error(::std::format!("plugin panic: {info}"));
                    }));
                    $init
                });
                f(handler)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn ssh_exec_events_handler_api_version() -> u64 {
                1
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn ssh_exec_events_handler_handle_exec_completed(
                ptr: u32,
                size: u32,
            ) -> u64 {
                $crate::abi::guest_call(ptr, size, |req| {
                    with_handler(|h| $crate::SSHExecEventsHandler::handle_exec_completed(h, req))
                })
            }
        }
    };
}
