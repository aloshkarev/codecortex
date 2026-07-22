//! Offline install: materialize embedded pack (no plugin/ tree required) and install into a temp repo.

use cortex_mcp::{
    AgentPackInstallOptions, ensure_extracted_pack, has_embedded_pack, install_agent_pack,
    materialize_agent_pack, pack_layout_valid, resolve_or_materialize_agent_pack,
};
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn materialize_and_install_without_plugin_checkout() {
    assert!(
        has_embedded_pack(),
        "binary must embed share/codecortex-agent-pack for this test"
    );

    // Isolate cache under temp so we do not touch the developer home cache.
    let cache_home = TempDir::new().expect("xdg");
    // SAFETY: test-only env; serial with other tests that may read XDG_DATA_HOME is acceptable.
    unsafe {
        std::env::set_var("XDG_DATA_HOME", cache_home.path());
    }

    let pack = materialize_agent_pack().expect("materialize embedded pack");
    assert!(pack_layout_valid(&pack));
    assert!(pack.join("skills").is_dir());
    assert!(pack.join("cursor/rules").is_dir() || pack.join("cursor").is_dir());
    assert!(pack.join("agents").is_dir());

    let again = ensure_extracted_pack().expect("cache hit");
    assert_eq!(again, pack);

    let target = TempDir::new().expect("repo");
    let mut opts = AgentPackInstallOptions::for_repo(target.path(), &pack);
    opts.overwrite = true;
    opts.non_interactive = true;
    opts.targets = Some(vec!["cursor".into(), "grok".into()]);
    let result = install_agent_pack(opts).expect("install from embedded extract");
    assert!(
        !result.installed.is_empty(),
        "expected installed paths, got none"
    );
    assert!(target.path().join(".cursor/skills").exists());
    assert!(
        target.path().join(".cursor/agents").exists()
            || target.path().join(".ai-sync/agents").exists()
    );
    assert!(
        target.path().join(".grok/skills").exists()
            || target.path().join(".ai-sync/skills").exists()
    );

    // resolve_or_materialize from an empty path still works via cache
    let orphan = PathBuf::from("/tmp/codecortex-no-plugin-parent");
    let resolved = resolve_or_materialize_agent_pack(&orphan, None).expect("resolve");
    assert!(pack_layout_valid(&resolved));

    unsafe {
        std::env::remove_var("XDG_DATA_HOME");
    }
}
