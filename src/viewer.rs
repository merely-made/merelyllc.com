//! Immutable browser-qualified Graphshell viewer; the site owns data and mounting.
use sha2::{Digest, Sha256};
/// The qualified application binaries: the only files admitted past the public-bytes scan's parser-constant rules.
pub const QUALIFIED_WASM: &[(&str, &str)] = &[
    (
        "pkg/webgl2/graphshell_web_bg.wasm",
        "56d96090e1038e8d7c39cbe7ee1e78e18b1899946992ebb1bde9e893eede3c6f",
    ),
    (
        "pkg/physics/graphshell_physics_bg.wasm",
        "82cc4a7675ceba48d6b912f1707ae545b4f1eb6590f1e53e1a3c59eb6ea9b2df",
    ),
];
pub const FILES: &[(&str, &[u8])] = &[
    (
        "viewer.js",
        include_bytes!("../assets/graphshell/viewer.js"),
    ),
    ("mount.js", include_bytes!("../assets/graphshell/mount.js")),
    (
        "styles.css",
        include_bytes!("../assets/graphshell/styles.css"),
    ),
    (
        "pkg/webgl2/graphshell_web.js",
        include_bytes!("../assets/graphshell/pkg/webgl2/graphshell_web.js"),
    ),
    (
        "pkg/webgl2/graphshell_web_bg.wasm",
        include_bytes!("../assets/graphshell/pkg/webgl2/graphshell_web_bg.wasm"),
    ),
    (
        "pkg/physics/graphshell_physics.js",
        include_bytes!("../assets/graphshell/pkg/physics/graphshell_physics.js"),
    ),
    (
        "pkg/physics/graphshell_physics_bg.wasm",
        include_bytes!("../assets/graphshell/pkg/physics/graphshell_physics_bg.wasm"),
    ),
    (
        "pkg/physics/worker.js",
        include_bytes!("../assets/graphshell/pkg/physics/worker.js"),
    ),
    (
        "pkg/webgl2/snippets/genet-presenter-9a7abb8b8cde2108/inline0.js",
        include_bytes!(
            "../assets/graphshell/pkg/webgl2/snippets/genet-presenter-9a7abb8b8cde2108/inline0.js"
        ),
    ),
    (
        "provenance.json",
        include_bytes!("../assets/graphshell/provenance.json"),
    ),
];
pub fn prefix() -> &'static str {
    static PREFIX: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PREFIX.get_or_init(|| {
        let mut digest = Sha256::new();
        for (name, bytes) in FILES {
            digest.update(name.as_bytes());
            digest.update(bytes);
        }
        format!(
            "graphshell/{}",
            &base16ct::lower::encode_string(&digest.finalize())[..12]
        )
    })
}
pub fn href(file: &str) -> String {
    format!("/{}/{file}", prefix())
}
