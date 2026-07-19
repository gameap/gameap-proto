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
