# Cargo.toml — implementation contract

Status: D2 candidate; unclaimed local design, not frozen.
Source: `rust/crates/common/Cargo.toml`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `e18af7884027933ae32f74721af173324037c3f8`. Complete source inspected. Proposed interfaces below are not existing APIs.

## Authority and observed manifest
Package vimbai_common inherits version, edition, license and authors from workspace. Direct dependencies serde, serde_json and bigdecimal all inherit workspace settings. Actual resolved versions, features, MSRV and transitive code are not established by this file alone.

## Proposed dependency contract
Preserve package identity and workspace inheritance. Common owns pure financial primitives and shared vocabulary; do not introduce database, HTTP, runtime or service dependencies. Review workspace Cargo.toml, Cargo.lock and feature graph before adding entropy or digest implementation dependencies. Prefer reviewed Safe Rust dependencies; verify native/unsafe transitive boundaries rather than assuming forbid(unsafe_code) proves entire graph safe. Exact decimal ingestion must preserve lexical precision: audit serde_json arbitrary_precision feature and all Value construction paths before enabling workspace-wide changes. Bigdecimal division behavior, scale representation and resource costs require pinned-version tests. If feature changes alter wire behavior, publish versioned migration and test all consumers. No unconditional network features. Test-only dependencies isolated from production.

## Build, security and recovery
Reproducible locked builds, dependency provenance, license review, SBOM, advisory review and platform matrix. Offline build uses verified cached sources; missing dependencies fail explicitly. Record resolved graph and toolchain digest in release evidence. Feature combinations must not change accounting semantics or enable test entropy in production. Rollback preserves readable financial records and historical digests. D4 requires workspace and consumer evidence; no manifest changes authorized by this local design.

## Acceptance criteria
1. Workspace inherited metadata resolves consistently.
2. Locked dependency graph is reproducible.
3. Common has no reverse service dependency.
4. Exact JSON decimal round-trip tested across supported features.
5. Dependency safety and native boundaries documented.
6. Offline locked build succeeds with verified cache.
7. Production excludes test entropy providers.
8. Feature matrix preserves financial semantics.
9. SBOM and license evidence matches resolved graph.
10. Upgrade and rollback preserve canonical wire compatibility.
