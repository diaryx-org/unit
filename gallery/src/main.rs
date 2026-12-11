//! The gallery, in a window drawn by Blitz (`native`) or in a browser
//! (`web`). `native` built for wasm32 is Blitz in a browser too: the same
//! drawing as the window's, into a canvas (`gallery/blitz`).

fn main() {
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    dioxus_native::launch(unit_gallery::Gallery);
    // A browser lists no system fonts, so the canvas draws with one face,
    // compiled in, for every family a stylesheet names.
    #[cfg(all(feature = "native", target_arch = "wasm32"))]
    {
        console_error_panic_hook::set_once();
        let fonts =
            dioxus_native::build_single_font_ctx(include_bytes!("../blitz/InterVariable.ttf"));
        dioxus_native::launch_cfg(
            unit_gallery::Gallery,
            Vec::new(),
            vec![Box::new(dioxus_native::Config::new().with_font_ctx(fonts))],
        );
    }
    #[cfg(all(feature = "web", not(feature = "native")))]
    dioxus_web::launch::launch_cfg(unit_gallery::Gallery, dioxus_web::Config::new());
}
