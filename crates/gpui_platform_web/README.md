# gpui_platform_web

The WebAssembly backend for [GPUI](https://gpui.rs) runs one top-level window
in a browser canvas. It prefers WebGPU and falls back to WebGL2.

Use [gpui_platform](https://crates.io/crates/gpui_platform) for `web_init` and
`application`. To request a specific graphics backend, use
`application_with_web_backend` with a `WebBackendPreference`.

[Browser example](https://github.com/zed-industries/gpui/tree/main/crates/gpui_platform_web/examples/hello_web) · [API reference](https://docs.rs/gpui_platform_web)
