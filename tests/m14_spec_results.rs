use std::fs;
use std::path::{Path, PathBuf};

use mer3ly_site::repositories::Authority;
use mer3ly_site::spec_coverage::CatalogSnapshot;
use mer3ly_site::spec_results;
use mer3ly_site::specs::SpecRegistry;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn authority() -> Authority {
    Authority::load(workspace_root()).expect("authority loads")
}

const REGISTRY: &str = r#"
schema = "mer3ly.spec-registry/v1"

[[spec]]
id = "ecma262"
name = "ECMAScript"
body = "Ecma"
catalog = "none"
suite = "test262"

[[spec]]
id = "lua-5.4"
name = "Lua 5.4"
body = "community"
catalog = "none"
suite = "lua-5.4-tests"

[[claim]]
spec = "ecma262"
repo = "vano"
relation = "implements"
depth = "partial"
verdict = "open"
measured_from = { path = "tests/metrics.json", format = "test262-metrics" }
source = "test"
verified_on = "2026-10-22"

[[claim]]
spec = "lua-5.4"
repo = "piccolo-fork"
relation = "implements"
depth = "partial"
verdict = "open"
measured_from = { path = "spec-results.toml", format = "spec-results" }
source = "test"
verified_on = "2026-10-22"
"#;

/// A scratch site root holding a fetched cache.
fn scratch(name: &str, manifest_sources: &[(&str, &str, &str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("spec-results-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join(spec_results::RESULTS_DIR);
    fs::create_dir_all(dir.join("vano/tests")).unwrap();
    fs::create_dir_all(dir.join("piccolo-fork")).unwrap();
    fs::write(
        dir.join("vano/tests/metrics.json"),
        r#"{ "results": { "pass": 7, "fail": 3 }, "total": 10 }"#,
    )
    .unwrap();
    fs::write(
        dir.join("piccolo-fork/spec-results.toml"),
        "schema = \"merely.spec-results/v1\"\n[[result]]\nspec = \"lua-5.4\"\nmeasured = { on = \"2026-10-21\", scope = \"suite\", files_all_pass = 2, files = 32 }\n",
    )
    .unwrap();
    let sources: Vec<String> = manifest_sources
        .iter()
        .map(|(repo, slug, git_ref, path)| {
            format!(
                r#"{{ "repo": "{repo}", "slug": "{slug}", "ref": "{git_ref}", "path": "{path}", "commit": "0123456789abcdef", "committed_on": "2026-10-20" }}"#
            )
        })
        .collect();
    fs::write(
        root.join(spec_results::SOURCES_FILE),
        format!(
            r#"{{ "fetched_on": "2026-10-22", "source": [{}] }}"#,
            sources.join(",")
        ),
    )
    .unwrap();
    root
}

const BOTH: [(&str, &str, &str, &str); 2] = [
    ("vano", "merely-made/vano", "main", "tests/metrics.json"),
    (
        "piccolo-fork",
        "merely-made/didgeridoo",
        "main",
        "spec-results.toml",
    ),
];

#[test]
fn committed_cache_supplies_every_measured_from_claim() {
    let mut registry = SpecRegistry::load(workspace_root()).expect("registry loads");
    let catalog = CatalogSnapshot::load(workspace_root()).expect("snapshot loads");
    registry
        .validate(&authority(), &catalog)
        .expect("registry validates");
    spec_results::apply(&mut registry, &authority(), workspace_root()).expect("cache applies");
    let from: Vec<_> = registry
        .claim
        .iter()
        .filter(|c| c.measured_from.is_some())
        .collect();
    assert!(!from.is_empty());
    for claim in from {
        let measured = claim.measured.as_ref().expect("filled from the cache");
        assert!(
            measured.scope.contains(" at "),
            "{} lacks its source commit",
            claim.spec
        );
    }
}

#[test]
fn fetched_files_fill_the_claims_with_their_source_commit() {
    let root = scratch("fill", &BOTH);
    let mut registry = SpecRegistry::parse(REGISTRY).unwrap();
    spec_results::apply(&mut registry, &authority(), &root).expect("applies");
    let vano = registry.claim[0].measured.as_ref().unwrap();
    assert_eq!((vano.wpt_pass, vano.wpt_total), (Some(7), Some(10)));
    assert_eq!(vano.on, "2026-10-20");
    assert!(
        vano.scope
            .ends_with("(merely-made/vano tests/metrics.json at 0123456789)")
    );
    let lua = registry.claim[1].measured.as_ref().unwrap();
    assert_eq!((lua.files_all_pass, lua.files), (Some(2), Some(32)));
    assert_eq!(lua.on, "2026-10-21");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_claim_picks_the_row_of_its_graphics() {
    let root = scratch("rows", &BOTH);
    let row = |graphics: &str, pass: u64| {
        format!(
            "[[result]]\nspec = \"lua-5.4\"\nmeasured = {{ on = \"2026-12-24\", scope = \"suite\", suite = \"lua\", commit = \"fedcba9876543210\", system = \"Linux\", graphics = \"{graphics}\", wpt_pass = {pass}, wpt_vary = 2, wpt_total = 32 }}\n"
        )
    };
    let file = root
        .join(spec_results::RESULTS_DIR)
        .join("piccolo-fork/spec-results.toml");
    let rows = [row("Vulkan", 20), row("DX12", 21)].concat();
    fs::write(file, format!("schema = \"merely.spec-results/v1\"\n{rows}")).unwrap();

    let mut registry = SpecRegistry::parse(REGISTRY).unwrap();
    let errors = spec_results::apply(&mut registry, &authority(), &root).unwrap_err();
    assert!(errors[0].contains("lua-5.4 has several rows"), "{errors:?}");

    let chosen = "format = \"spec-results\", graphics = \"DX12\"";
    let text = REGISTRY.replacen("format = \"spec-results\"", chosen, 1);
    let mut registry = SpecRegistry::parse(&text).unwrap();
    spec_results::apply(&mut registry, &authority(), &root).expect("applies");
    let lua = registry.claim[1].measured.as_ref().unwrap();
    assert_eq!((lua.wpt_pass, lua.wpt_vary), (Some(21), Some(2)));
    let facts = "suite (lua at fedcba9876; Linux; DX12; merely-made/didgeridoo spec-results.toml";
    assert!(lua.scope.starts_with(facts), "{}", lua.scope);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_source_missing_from_the_fetch_is_an_error() {
    let root = scratch("missing", &BOTH[..1]);
    let mut registry = SpecRegistry::parse(REGISTRY).unwrap();
    let errors = spec_results::apply(&mut registry, &authority(), &root).unwrap_err();
    assert!(errors[0].contains("merely-made/didgeridoo spec-results.toml@main is not in"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sources_resolve_through_the_migration_ledger() {
    let registry = SpecRegistry::parse(REGISTRY).unwrap();
    let sources = spec_results::sources(&registry, &authority()).unwrap();
    let listed: Vec<_> = sources
        .iter()
        .map(|s| (s.slug.as_str(), s.git_ref.as_str()))
        .collect();
    assert_eq!(
        listed,
        [
            ("merely-made/didgeridoo", "main"),
            ("merely-made/vano", "main")
        ]
    );
}

#[test]
fn measured_and_measured_from_together_are_rejected() {
    let text = REGISTRY.replacen(
        "measured_from = { path = \"tests/metrics.json\", format = \"test262-metrics\" }",
        "measured_from = { path = \"tests/metrics.json\", format = \"test262-metrics\" }\nmeasured = { on = \"2026-10-22\", scope = \"x\", wpt_pass = 1, wpt_total = 2 }",
        1,
    );
    let registry = SpecRegistry::parse(&text).unwrap();
    let catalog = CatalogSnapshot::load(workspace_root()).unwrap();
    let errors = registry.validate(&authority(), &catalog).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("has both measured and measured_from"))
    );
}

#[test]
fn roadmap_distinguishes_outcomes_without_inventing_missing_counts() {
    let root = scratch("outcomes", &BOTH);
    let file = root
        .join(spec_results::RESULTS_DIR)
        .join("piccolo-fork/spec-results.toml");
    let detailed = r#"schema = "merely.spec-results/v1"
[[result]]
spec = "lua-5.4"
measured = { on = "2026-12-29", scope = "suite", wpt_pass = 20, wpt_vary = 2, wpt_total = 32 }
outcomes = { failed = 4, unsupported = 3, outside_profile = 2, untested = 1 }
"#;
    fs::write(&file, detailed).unwrap();
    let mut registry = SpecRegistry::parse(REGISTRY).unwrap();
    let authority = authority();
    let provenance = spec_results::apply(&mut registry, &authority, &root).unwrap();
    let catalog = CatalogSnapshot::load(workspace_root()).unwrap();
    let roadmap = mer3ly_site::spec_roadmap::Roadmap::build(
        &registry,
        &provenance,
        &catalog,
        REGISTRY,
        &authority,
    );
    assert_eq!(roadmap.measured[0].count, "7 / 10 passing");
    assert_eq!(
        roadmap.measured[1].count,
        "20 / 32 passing, 2 varying between runs, 4 failed, 3 unsupported, 2 outside profile, 1 untested"
    );
    assert!(roadmap.measured[1].source_label.contains("0123456789"));
    fs::write(
        &file,
        detailed.replace("3, outside_profile", "2, outside_profile"),
    )
    .unwrap();
    let errors = spec_results::apply(&mut registry, &authority, &root).unwrap_err();
    assert!(errors[0].contains("add up to 31"), "{errors:?}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn owl_is_one_entry_with_independent_named_counts() {
    let root = scratch("owl", &BOTH);
    let source = REGISTRY.replace("lua-5.4", "owl2-profiles").replace(
        "format = \"spec-results\"",
        "format = \"spec-results\", engine = \"mere\"",
    );
    let path = root
        .join(spec_results::RESULTS_DIR)
        .join("piccolo-fork/spec-results.toml");
    let render = |contents: &str| {
        fs::write(&path, contents).unwrap();
        let mut registry = SpecRegistry::parse(&source).unwrap();
        let authority = authority();
        let provenance = spec_results::apply(&mut registry, &authority, &root)?;
        let catalog = CatalogSnapshot::load(workspace_root()).unwrap();
        let roadmap = mer3ly_site::spec_roadmap::Roadmap::build(
            &registry,
            &provenance,
            &catalog,
            &source,
            &authority,
        );
        assert_eq!(roadmap.measured.len(), 2);
        Ok::<_, Vec<String>>(roadmap.measured[1].count.clone())
    };
    let mut text = "schema = \"merely.spec-results/v1\"\n".to_owned();
    let row = |engine: &str, a, b| {
        format!(
            "[[result]]\nspec = \"owl2-profiles\"\nmeasured = {{ on = \"2026-12-30\", scope = \"suite\", engine = \"{engine}\", wpt_pass = {a}, wpt_total = {b} }}\n"
        )
    };
    text += &row("mere", 101, 126);
    assert_eq!(render(&text).unwrap(), "101 / 126 passing");
    text += &row("mere-owl-labels", 244, 273);
    assert!(render(&text).is_err());
    for (key, a, b) in [
        ("rdf", 5, 5),
        ("supplementary", 16, 16),
        ("grammar", 273, 273),
        ("direct", 9, 9),
    ] {
        text += &row(&format!("mere-owl-{key}"), a, b);
    }
    let result = render(&text).unwrap();
    for expected in [
        "RL rules: 101 / 126",
        "conclusions: 16 / 16",
        "Direct Semantics: 9 / 9",
        "RDF-Based Semantics: 5 / 5",
        "labels: 244 / 273",
        "grammar: 273 / 273",
        "overlap",
    ] {
        assert!(result.contains(expected), "{result}")
    }
    assert!(render(&text.replace("mere-owl-rdf", "mere-owl-other")).is_err());
    assert!(render(&text.replace("mere-owl-rdf", "mere-owl-direct")).is_err());
    fs::remove_dir_all(root).unwrap();
}
