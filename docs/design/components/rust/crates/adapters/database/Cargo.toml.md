# Cargo.toml — implementation contract

Source: `rust/crates/adapters/database/Cargo.toml`. Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `66239ab975d89d74e8ba8c2e9ca94e25f8eb3879`. Complete source inspection; proposed D2 candidate, unclaimed local draft. D4 requires consumer and backend reconciliation.

## Authority and observed manifest
Package vimbai_store inherits workspace version, edition, license and authors. Dependencies: neo4j 0.2, vimbai_common local path ../../common, workspace serde and serde_json, rusqlite 0.42.0 bundled, postgres 0.19 with with-serde_json-1. Dev: tempfile 3, vimbai_test_support ../../../tests/support. Description still says Neo4j-backed although choose.rs selects PostgreSQL. Manifest has no explicit feature partition. Bundled SQLite is a native dependency, not proof of an entirely Safe Rust dependency tree.

## Proposed dependency contract
Retain existing package identity and workspace authority. Update description to backend-neutral scoped persistence. Proposed features `sqlite`, `postgres`, `legacy-neo4j`, `test-support` (names provisional); default feature set must be selected only after workspace consumer and deployment build review. Map each optional dependency to its owning backend; gate module exports and adapter construction consistently; preserve existing builds during transition. Core semantic interfaces, schemas and error types cannot depend on a driver type. Common owns Money and shared primitives. Dev-only fixtures must not enter production builds. No backend selection by incidental compiled feature; choose.rs requires explicit deployment configuration and verified capabilities. Do not introduce new dependencies until lockfile, license, advisories, target compatibility and actual API requirements are reviewed.

## Build and operational invariants
For each supported target record exact toolchain, feature set, lockfile digest, native library provenance, SBOM and build/test results. Verify minimal core, each backend, supported combinations and workspace consumers; offline build from approved dependency cache. Forbid unsafe code in first-party Rust; audit and isolate native/unsafe dependency boundaries, including bundled SQLite. No claim of pure Rust for native SQLite. If policy requires all transitive code Safe Rust, select replacement only after equivalent durability and portability conformance. Resource policies runtime-configurable, not compile-time business ceilings. Dependency failure affects only selected adapter/profile; unsupported combinations fail explicitly. No automatic database fallback. Upgrade through compatibility tests, migration rehearsal and rollback-safe release evidence.

## Acceptance criteria
1. Package identity and workspace metadata remain compatible.
2. Core build does not require an unselected driver after feature migration.
3. Each supported backend compiles and passes shared conformance suite.
4. Unsupported feature/profile combination fails explicitly.
5. Legacy Neo4j support cannot change deployment selection.
6. Production dependency graph excludes test-only fixtures.
7. Native and unsafe dependency boundaries are inventoried and reviewed.
8. Lockfile and feature-specific SBOM are reproducible and verified.
9. Supported offline builds require no undeclared network dependency.
10. Workspace consumer and migration compatibility evidence precedes feature-default changes.
