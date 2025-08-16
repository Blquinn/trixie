fn main() {
    // Set default style to cupertino
    if let Err(_) = std::env::var("SLINT_STYLE") {
        std::env::set_var("SLINT_STYLE", "cupertino");
    }

    slint_build::compile("ui/app-window.slint").expect("Slint build failed");
}
