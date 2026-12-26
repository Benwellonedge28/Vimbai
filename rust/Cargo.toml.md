# File companion: Cargo.toml

**Exact source:** [rust/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/Cargo.toml)

**Git blob:** `b509c6f4df352a5d178b678eb7affce1419792e9` · 2864 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Declares the Rust workspace and includes platform offline-sync among members.

**Per-file requirement:** Retain workspace ownership and dependency direction; validate new crate selection against workspace metadata and prevent platform or UI from replacing kernel ownership.

**Acceptance (NotRun):** Given standard and opt-in feature graphs, compare actual selected packages and no-unsafe checks; a missing member or unqualified feature stops that lane without changing legacy feature defaults.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Implementation upgrade

Record the exact selected workspace members and active features for each readiness run. The nested native workspace is outside the default calculation workspace; adding a member under it cannot silently increase the qualified scope of a previous default run.

## Proposed acceptance (NotRun)

Compare the selected member set for the root Rust workspace and a separately selected native workspace using their own pinned manifests. A default run may qualify offline-sync only when selected and must not claim the excluded native members; a missing expected member blocks that lane.

---

## Reconciled contract: Rust workspace manifest contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Rust workspace manifest contract

D2 candidate; source rust/Cargo.toml, blob b509c6f4df352a5d178b678eb7affce1419792e9, complete inspection at commit 0801fdb6807c99f985a6a8ace878cf9de42345c6.

### Authority and observed state
Resolver 2, edition 2021, proprietary workspace package metadata. Explicit members cover apps, adapters, domains, application, platform, kernel, calculations, tests and xtask. Native workspace is intentionally separate because of libpython. Shared serde derive, serde_json preserve_order and bigdecimal serde; release LTO true and codegen-units 1. This manifest owns build membership and shared dependency defaults, not accounting rules or deployment authorization.

### Proposed contract
Generate a reviewed inventory from cargo metadata --locked --offline --format-version 1 for each supported target and feature profile. Record package ID, manifest path, dependency kind, resolved version, enabled features, target predicates and source digest. Compare members against tracked manifests, explicitly classify exclusions and separate workspaces; fail on unexplained drift. Resolve build, host/proc-macro and target dependencies separately. Reject cycles and forbidden layer edges; calculation crates must not depend on network/storage adapters. Check feature unification across selected roots, not just individual manifests. Keep exact decimal wire semantics independent of serde_json map ordering; canonical signed encoding is a separate contract.

### Build profiles and resources
Retain current release profile as compatibility baseline until measurements approve alternatives. Proposed named profiles for constrained development, optimized deployment and diagnostics; select explicitly in CI, record compiler version, target, flags, features, profile and lock digest. Derive concurrency from measured available memory and CPU with operator override; fail clearly on insufficient resources, never disable integrity checks to fit. No runtime dependency on build infrastructure. Vendor verified dependencies for offline builds. Native workspace gets independent lock, toolchain and FFI review; first-party forbid unsafe is not proof of transitive safety.

### Migration and failure handling
Inventory existing consumers before changing shared versions or features. Update manifest and lock together in reviewed changes, compare metadata and SBOM, build affected reverse dependencies and run financial compatibility tests. Retain previous signed artifact and schema compatibility evidence for rollback; do not roll back persisted data blindly. No secret-bearing build logs or unrestricted build-script network access. Independent deployment profiles must not require unrelated service credentials.

### Acceptance criteria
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
