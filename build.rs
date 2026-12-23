//! Puts the icon in the Windows exe, for Explorer and pinned shortcuts.

fn main() {
    println!("cargo::rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .compile()
        .expect("could not embed assets/icon.ico");
}
