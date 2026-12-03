# Rust workspace manifest contract

D2 candidate; source rust/Cargo.toml, blob b509c6f4df352a5d178b678eb7affce1419792e9, complete inspection at commit 0801fdb6807c99f985a6a8ace878cf9de42345c6.

## Authority and observed state
Resolver 2, edition 2021, proprietary workspace package metadata. Explicit members cover apps, adapters, domains, application, platform, kernel, calculations, tests and xtask. Native workspace is intentionally separate because of libpython. Shared serde derive, serde_json preserve_order and bigdecimal serde; release LTO true and codegen-units 1. This manifest owns build membership and shared dependency defaults, not accounting rules or deployment authorization.

## Proposed contract
Generate a reviewed inventory from cargo metadata --locked --offline --format-version 1 for each supported target and feature profile. Record package ID, manifest path, dependency kind, resolved version, enabled features, target predicates and source digest. Compare members against tracked manifests, explicitly classify exclusions and separate workspaces; fail on unexplained drift. Resolve build, host/proc-macro and target dependencies separately. Reject cycles and forbidden layer edges; calculation crates must not depend on network/storage adapters. Check feature unification across selected roots, not just individual manifests. Keep exact decimal wire semantics independent of serde_json map ordering; canonical signed encoding is a separate contract.

## Build profiles and resources
Retain current release profile as compatibility baseline until measurements approve alternatives. Proposed named profiles for constrained development, optimized deployment and diagnostics; select explicitly in CI, record compiler version, target, flags, features, profile and lock digest. Derive concurrency from measured available memory and CPU with operator override; fail clearly on insufficient resources, never disable integrity checks to fit. No runtime dependency on build infrastructure. Vendor verified dependencies for offline builds. Native workspace gets independent lock, toolchain and FFI review; first-party forbid unsafe is not proof of transitive safety.

## Migration and failure handling
Inventory existing consumers before changing shared versions or features. Update manifest and lock together in reviewed changes, compare metadata and SBOM, build affected reverse dependencies and run financial compatibility tests. Retain previous signed artifact and schema compatibility evidence for rollback; do not roll back persisted data blindly. No secret-bearing build logs or unrestricted build-script network access. Independent deployment profiles must not require unrelated service credentials.

## Acceptance criteria
1. Every tracked manifest is a member or documented exclusion.
2. Locked offline metadata succeeds for each approved profile.
3. Forbidden dependency edges fail validation.
4. Feature unification is recorded and reviewed.
5. Exact decimal round trips survive dependency changes.
6. Native workspace remains separately testable.
7. Resource-constrained builds use explicit measured budgets.
8. Build provenance binds compiler, source, lock and profile.
9. Dependency updates include reverse-consumer tests.
10. No release without signed provenance and reviewed exceptions.

Consumer manifests, toolchain configuration, CI and full lockfile review remain open.
