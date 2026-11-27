fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let link_path = std::path::Path::new(&out_dir).join("libxkbcommon-x11.so");
    if !link_path.exists() {
        let sys_lib = std::path::Path::new("/usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0");
        if sys_lib.exists() {
            let _ = std::os::unix::fs::symlink(sys_lib, &link_path);
        }
    }
    println!("cargo:rustc-link-search=native={}", out_dir);
}
