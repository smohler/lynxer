//! Windows only: embed the version resource into lynxer.exe (product name,
//! version, description, copyright), which Explorer, Installed apps and code
//! signing (SignPath requires it on every signed file) read. Needs rc.exe from
//! the Windows SDK, part of the MSVC Build Tools' C++ workload. Without it the
//! build still succeeds with a warning; `just test::msi` then fails its
//! metadata check, so no installer ships an exe without it.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    #[cfg(windows)]
    embed();
}

#[cfg(windows)]
fn embed() {
    let mut res = winresource::WindowsResource::new();
    res.set("ProductName", "lynxer")
        .set("FileDescription", env!("CARGO_PKG_DESCRIPTION"))
        .set("ProductVersion", env!("CARGO_PKG_VERSION"))
        .set("OriginalFilename", "lynxer.exe")
        .set(
            "LegalCopyright",
            "Copyright (c) 2026 Samuel Mohler. MIT OR Apache-2.0",
        );
    if let Err(e) = res.compile() {
        println!("cargo:warning=lynxer.exe has no version resource ({e}); install the Windows SDK");
    }
}
