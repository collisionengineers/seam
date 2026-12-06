fn main() {
    // iced 0.14: a widget built, no window.
    let _: iced::Element<(), iced::Theme, iced::Renderer> = iced::widget::text("hello").into();
}
