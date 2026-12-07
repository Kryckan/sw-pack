//! Gives the Windows program its icon. Does nothing on other systems.
fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/icons/sw-pack.ico");
        res.set("ProductName", "SW Pack");
        res.set("FileDescription", "SW Pack");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon not embedded: {e}");
        }
    }
    println!("cargo:rerun-if-changed=packaging/icons/sw-pack.ico");
}
