fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=res/pixelperch.ico");
    // Load system DLLs from System32 only to prevent DLL hijacking when run from Downloads.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    embed_resource::compile("res/app.rc", embed_resource::NONE)
        .manifest_required()
        .expect("failed to compile res/app.rc");
}
