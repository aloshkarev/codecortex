fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let docs = manifest_dir.join("../../docs");
    let proto = docs.join("a2a.proto");

    println!("cargo:rerun-if-changed={}", proto.display());
    println!("cargo:rerun-if-changed={}", docs.join("google").display());

    // Agent pack embedded via rust-embed from share/codecortex-agent-pack
    let share_pack = manifest_dir.join("../../share/codecortex-agent-pack");
    let plugin_pack = manifest_dir.join("../../plugin/codecortex");
    println!("cargo:rerun-if-changed={}", share_pack.display());
    if share_pack.join("skills").is_dir() && share_pack.join("cursor").is_dir() {
        // OK — binary will embed share/
    } else if plugin_pack.join("skills").is_dir() && plugin_pack.join("cursor").is_dir() {
        println!(
            "cargo:warning=share/codecortex-agent-pack missing layout; run plugin/codecortex/scripts/sync-from-docs.sh before release so the embedded pack is complete"
        );
    } else {
        println!(
            "cargo:warning=no agent pack at share/codecortex-agent-pack or plugin/codecortex — embedded pack may be empty"
        );
    }

    tonic_prost_build::configure()
        .build_server(true)
        .build_client(false)
        .extern_path(".google.protobuf.Struct", "::prost_types::Struct")
        .extern_path(".google.protobuf.Timestamp", "::prost_types::Timestamp")
        .extern_path(".google.protobuf.Value", "::prost_types::Value")
        .compile_protos(&[proto], &[docs])?;
    Ok(())
}
