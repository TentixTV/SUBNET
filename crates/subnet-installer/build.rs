use std::{env, fs, path::PathBuf};

// Packs the release SUBNET.exe into the installer. Without SUBNET_PAYLOAD the
// installer still builds, but has nothing to install.
fn main() {
    println!("cargo:rerun-if-env-changed=SUBNET_PAYLOAD");
    println!("cargo:rerun-if-changed=res/installer.rc");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("payload.exe");
    match env::var("SUBNET_PAYLOAD") {
        Ok(p) if !p.is_empty() => {
            println!("cargo:rerun-if-changed={p}");
            fs::copy(&p, &out).expect("SUBNET_PAYLOAD not found");
        }
        _ => {
            fs::write(&out, b"").unwrap();
        }
    }
    slint_build::compile("ui/installer.slint").expect("installer UI failed to compile");
    embed_resource::compile("res/installer.rc", embed_resource::NONE).manifest_optional().unwrap();
}
