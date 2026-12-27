fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-env-changed=SDL2_LIB_DIR");
        if let Ok(path) = std::env::var("SDL2_LIB_DIR") {
            println!("cargo:rustc-link-search=native={path}");
        }
        return;
    }
    #[cfg(unix)]
    {
        // Mint ships the versioned SDL runtime without the development symlink.
        let dir = std::env::var("OUT_DIR").unwrap();
        let link = format!("{dir}/libSDL2.so");
        if !std::path::Path::new(&link).exists() {
            std::os::unix::fs::symlink("/usr/lib/x86_64-linux-gnu/libSDL2-2.0.so.0", link).unwrap();
        }
        println!("cargo:rustc-link-search=native={dir}");
    }
}
