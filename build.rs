fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    // Only when building for Windows: embed the app icon as resource id 1,
    // which platform.rs loads for the tray icon.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        #[cfg(windows)]
        {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            // Shown in the .exe's Properties > Details (the version comes from Cargo.toml).
            res.set("ProductName", "RetroClicker");
            res.set("FileDescription", "RetroClicker");
            res.compile().expect("failed to embed the app icon");
        }
    }
}