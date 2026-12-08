fn main() {
    // tauri-build does not declare the icon files as build-script inputs, so a
    // regenerated icon can otherwise keep the previous Windows executable icon
    // cached in `resource.lib`. Declare every bundled icon explicitly.
    for icon in [
        "icons/32x32.png",
        "icons/64x64.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/icon.png",
        "icons/icon.ico",
        "icons/icon.icns",
    ] {
        println!("cargo:rerun-if-changed={icon}");
    }
    tauri_build::build();
}
