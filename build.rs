fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Windows gives an app's first thread 1 MB of stack, and deep work needs more.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") { println!("cargo:rustc-link-arg-bins=/STACK:33554432"); }
}
