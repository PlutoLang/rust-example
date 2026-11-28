fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").expect("CARGO_CFG_TARGET_OS not set");
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH not set");
    let os = match target_os.as_str() {
        "windows" => "windows",
        "linux" => "linux",
        //"macos" => "macos",
        other => panic!("unsupported target OS for libpluto: {other}"),
    };
    let arch = match target_arch.as_str() {
        "x86_64" => "x64",
        //"aarch64" => "arm64",
        other => panic!("unsupported target architecture for libpluto: {other}"),
    };
    println!("cargo:rustc-link-search=libplutostatic/{os}-{arch}");
    if os == "linux" {
        println!("cargo:rustc-link-lib=stdc++");
        println!("cargo:rustc-link-lib=resolv");
    }
}
