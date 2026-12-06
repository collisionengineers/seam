fn main() {
    // gpui-pre 0.3.15 (what gpui-component 0.12 is built on) has no
    // `Application::new`: a platform layer must be injected from a crate that
    // is not on crates.io. A widget is built here to link the libraries.
    let _ = gpui_component::button::Button::new("b");
    let _: gpui::SharedString = "hello".into();
}
