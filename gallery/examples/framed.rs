//! An app in unit's `Frame`, in a window: `unit_gallery::framed`.

use dioxus::prelude::*;

#[allow(non_snake_case)]
fn App() -> Element {
    let editor = std::env::args().any(|a| a == "--editor");
    rsx! { unit_gallery::framed::Framed { editor } }
}

fn main() {
    dioxus_native::launch(App);
}
