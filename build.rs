fn main() {
    //println!("cargo:rustc-link-lib=static=libcmt");
    //println!("cargo:rustc-link-lib=dylib=msvcrt");

    // So we can find pluto.lib
    println!("cargo:rustc-link-search=.");
}
