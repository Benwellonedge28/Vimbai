# File companion: Cargo.lock

**Exact source:** [rust/Cargo.lock](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/Cargo.lock)

**Git blob:** `1d147db75fcb65c1960908dc1410cc164df41c9f` · 106303 bytes · mode `100644`

**Profile and scope:** Lockfile. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Implementation upgrade

Review the exact locked package identity including version and source rather than a name-only list. Readiness must not rewrite the lock automatically; any intentional resolution change carries its own reviewed baseline.

## Proposed acceptance (NotRun)

Given two resolved entries with equal names and different versions or sources, keep both in change evidence. Attempt an offline locked validation with one required artifact absent; report blocked rather than rewriting the lock or treating it as a successful build.

---

## Reconciled contract: Workspace lockfile and supply-chain contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Workspace lockfile and supply-chain contract

D2 candidate. Source rust/Cargo.lock, blob e155170544dbe2ab992fd7eb27d1b89afb9e5d35 at commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Only characters 1–12000 of 106103 inspected. Observed format version 4, registry checksums, multiple async-io/async-lock versions, bigdecimal 0.4.11, aws-lc-rs 1.19.0 and aws-lc-sys 0.47.0 with cc/cmake/pkg-config dependencies. These are repository observations, not independent verification of registry authenticity or safety.

### Authority and algorithm
Cargo owns generated lockfile syntax and resolution. Never hand-edit package entries. Proposed verification pipeline: parse entire lock with supported Cargo; derive graph using locked metadata for each target/profile; identify nodes by name/version/source, not name alone; verify registry archives against lock checksums and approved source policy; verify git dependencies against immutable revisions and reviewed source; hash vendor tree; generate per-artifact SBOM with host/build/runtime classifications. Record lock digest, source commit, compiler and feature graph. Reject missing archives, mismatched checksums, unapproved sources and unresolved graph edges. A checksum proves matching bytes, not publisher trust or absence of vulnerabilities.

### Security and resilience
Review build scripts, proc macros, native libraries, unsafe code and licenses separately. Run builds without deployment credentials, with isolated writable output and denied network after verified fetch. Audit advisories using dated signed or otherwise authenticated local snapshots; stale snapshot is explicit evidence state, not clean bill of health. Exceptions bind package identity, target, reason, owner, expiry and compensating controls. Store verified artifacts and vendor bundles independently for sovereign offline builds. Budget disk, memory and build time; stop safely on exhaustion. Multiple versions are not automatically defects: reconcile only after API/ABI and financial behavior checks.

### Change control
Use targeted Cargo updates in a reviewed branch, compare complete graph and checksums, run locked tests and reproducibility checks. Preserve old lock and signed release for recovery. Do not claim bit-for-bit reproducibility until independent builds demonstrate it. No implicit dependency upgrades during production deployment.

### Acceptance criteria
1. Full lock parses with approved Cargo.
2. Manifest and lock agree under --locked.
3. Every resolved archive matches approved checksum/source.
4. Offline build succeeds from verified vendor bundle.
5. Tampered archive fails before execution.
6. SBOM distinguishes build and runtime dependencies.
7. Native and unsafe boundaries have explicit review.
8. Advisory snapshot age and exceptions are recorded.
9. Update diff includes all changed transitive nodes.
10. Independent reproducibility evidence is retained.

Remaining 94103 characters, actual registry verification, full dependency graph and CI execution outstanding.


### Batch 386 — Workspace lockfile integrity and dependency authority

#### 14.1 Document identity

**Work package** Workspace lockfile integrity and dependency authority · P1, P8

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/Cargo.lock` · **Design path** `rust/Cargo.lock.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `e155170544dbe2ab992fd7eb27d1b89afb9e5d35` · **Review** Complete TOML parse and locked graph reference validation. Source and build attestations remain pending.

**Authority and responsible component** Workspace dependency governance. Cargo resolves packages, the workspace controls approved dependency provenance and build profiles.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Own analysis of the pinned workspace lockfile and evidence required to reproduce the resolved graph. Edition and toolchain policy remain with root manifests and CI.

#### 14.3 Existing implementation

The workspace lockfile is format 4 with 452 package records, including 72 source-less local records and 380 crates.io registry records. Its pinned SHA-256 is `28414a7d9da7771e928dd78694b300dc5718ddc5158439f7696d111f39822de5`. Store locks `rusqlite 0.42.0`, `libsqlite3-sys 0.40.0`, `postgres 0.19.14`, `tokio-postgres 0.7.18` and `neo4j 0.2.0`. The nested `ledger-core/Cargo.lock` parses as format 4 with 38 records. Workspace edition is 2021 and the root toolchain uses an unpinned stable channel. Structural lock analysis does not establish active features or audited dependency code.

#### 14.4 Architectural design

Keep this lockfile the workspace resolution authority for cargo locked workflows. Record target, feature profile, selected compiler and package provenance in release evidence. Map direct and transitive locked dependencies to application/workspace owners and independently audit external unsafe/native boundaries.

#### 14.5 Directory and file structure

`rust/Cargo.toml` owns workspace dependencies, `rust/Cargo.lock` locks versions and source digests. Root `rust-toolchain.toml` declares toolchain policy. Review `.github/workflows/library-ci.yml` and preflight callers for covered profiles. Preserve nested lockfile provenance until its actual standalone consumers are verified.

#### 14.6 File-level specifications

Use format-4 package identity as name, version and source. Resolve each dependency string to one package ID, requiring version/source qualifiers where ambiguous. Validate registry checksums as 64 hex digits. Generate resolved edge evidence with both package keys, then use Cargo locked metadata with the approved profile to validate active edges and features.

#### 14.7 Behavioural contracts

CI classifies requested source, manifest and lock changes through dependency owner review. A build changing the resolved graph without a reviewed lockfile change fails. Release uses verified source material and a recorded toolchain. Offline rebuild must fail clearly when content is missing and use verified dependencies when installed.

#### 14.8 Data contracts

Keep dependency graph, target/feature sets, versioned SBOM, licenses and scanner snapshot distinct. Record hashes for lockfile, normalized resolution and build artifact. Registry checksums authenticate acquired source bytes against lockfile evidence, while the package owner/review controls acceptance of that evidence.

#### 14.9 Financial invariants

A dependency upgrade must preserve exact money, ledger and storage integrity contracts. Confirm transitive Decimal, JSON, signing and database driver behavior on financial conformance vectors.

#### 14.10 Error handling

Detect malformed package entries, ambiguous/missing edge targets, invalid checksums, unsupported source, policy conflict and manifest drift. Report package ID and build context without private registry tokens or deployment variables.

#### 14.11 Integration

Review store, identity, wire, RBAC, ABAC and their dependents against the relevant target/features. Verify rusqlite's bundled native dependency separately. Qualify PostgreSQL TLS choices before a security-sensitive dependency change. Keep Cargo target/feature evidence separate from textual dependency extraction.

#### 14.12 Migration

Pin baseline digest, diff the previous approved graph, classify package changes and run compatibility checks before committing any future lock changes. Preserve edition 2021 and root toolchain policy unless authorities approve a migration. A toolchain used for reproducible releases is recorded in release provenance.

#### 14.13 Security and privacy

Inspect unsafe and native external boundaries, source availability and advisory/license references using approved tooling during conformance. Establish the exact dependency versions first. No claims of vulnerability absence or license compatibility follow from TOML structure.

#### 14.14 Resource management

Parse incrementally or under bounded CI resources and generate stable graph output. Budget graph traversal by package and edge work without arbitrarily excluding large workspaces. Package identities remain versioned protocol data.

#### 14.15 Implementation sequence

Validate structural graph → map manifests and consumers → obtain active target/feature metadata → classify native/cryptographic boundaries → produce SBOM and build provenance → run versioned acceptance.

#### 14.16 Verification

Plan `all_locked_refs_resolve_uniquely`, `registry_checksums_are_present_and_valid`, `locked_build_keeps_resolution`, `offline_build_from_verified_sources_matches`, and `native_boundary_is_attested_for_every_target`. Structural graph checks ran in this batch. Cargo builds, advisory checks and SBOM generation require separate evidence.

#### 14.17 Acceptance criteria

Accept lockfile structure when every entry and edge validates and identity is stable. D4 requires approved standalone-lock consumers, release profiles and dependency audit ownership. Production evidence requires verified bytes, feature/target graphs and rebuilt release artifacts under recorded policy.

#### 14.18 Outstanding decisions

Confirm nested lockfile ownership, supported compiler baselines for reproducible builds, active feature matrix and native, license and advisory coverage. No first-party or dependency tests executed.
