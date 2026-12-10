fn main() {
    slint_build::compile("ui/app.slint").expect("SUBNET UI failed to compile");
    embed_resource::compile("res/app.rc", embed_resource::NONE).manifest_optional().unwrap();
}
