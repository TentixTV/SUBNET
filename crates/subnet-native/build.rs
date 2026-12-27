fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.ico");
    println!("cargo:rerun-if-changed=lang");
    let words = slint_build::CompilerConfiguration::new().with_bundled_translations("lang").with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/app.slint", words).expect("SUBNET UI failed to compile");
    embed_resource::compile("res/app.rc", embed_resource::NONE).manifest_optional().unwrap();
}
