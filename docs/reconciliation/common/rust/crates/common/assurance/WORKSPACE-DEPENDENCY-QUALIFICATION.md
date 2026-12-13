# Workspace dependency qualification — Batch 50

Status: proposed design gates; no executable qualification. Source baseline: a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Evidence

| Source | Git blob | Observation |
|---|---|---|
| rust/Cargo.toml | b509c6f4df352a5d178b678eb7affce1419792e9 | resolver 2; edition 2021; explicit Common root member; no specialist Common members; native workspace separate |
| rust/crates/common/Cargo.toml | e18af7884027933ae32f74721af173324037c3f8 | vimbai_common inherits package metadata; serde, serde_json, bigdecimal only direct dependencies |
| rust/crates/common/src/lib.rs | 73ad8040a697df04af553b24bb660f5b624d1a4a | forbid unsafe_code; 12 public modules; Money, MoneyError and service_id reexports |

## Dependency gates

WD-01: Preserve existing package name and public imports until consumer inventory and compatibility tests pass. Obtain cargo metadata --locked --format-version 1 for every supported workspace and target; record package IDs, features, target predicates and dependency kinds. Manifest inspection alone cannot establish resolved graph correctness.

WD-02: Before registering any specialist package, map its candidate FC paths to one owning package and explicitly enumerate permitted dependencies. Common foundations cannot depend on domains, runtime, database adapters or Ledger Core. A facade must not depend on a specialist that depends back on that facade. Extract a lower-level primitive package only after reviewing the existing ownership register and approving the graph; do not introduce a second Money type.

WD-03: Validate normal, build and development dependency graphs separately and reject production cycles. Review feature unification, optional edges, target-specific edges and build scripts. Test minimal and supported feature combinations; do not infer all-target support from host builds.

WD-04: Preserve py_round, py_round2 and py_float_repr as compatibility-only interfaces until callers migrate. Prohibit their use in authoritative monetary ingress and posting. Test legacy Python parity separately from exact decimal semantics; nonfinite values and resource-exhausting precision requests must be rejected at authoritative boundaries.

WD-05: favorable_adverse is a legacy sign-based interpretation (zero is Adverse). Do not silently change it; migrate business interpretation to the owning calculation policy after caller review. with_id is JSON compatibility stamping, not authoritative identity minting. Test non-object inputs and existing id replacement before migration.

WD-06: secret_from_environment and secret_from implement precedence VIMBAI_JWT_SECRET then JWT_SECRET, trimming and ignoring empty values. Preserve compatibility until platform identity/configuration ownership is approved and both token issuers and verifiers migrate together. Never expose secret values in diagnostics. Pure calculation APIs must not acquire process secrets.

## Proposed implementation sequence

1. Freeze source baseline and capture resolved dependency graph, lockfile and consumer inventory.
2. Qualify exact primitives and compatibility facade with independent vectors; reconcile SRC and ADR contracts.
3. Introduce reference foundations in topological order derived from approved CO/DA ownership edges; do not assume directory order is dependency order.
4. Qualify mathematical foundations and contractual interfaces against shared primitives, including offline replay and typed errors.
5. Migrate consumers incrementally, compare old/new outputs, and require explicit approval for intentional semantic differences.
6. Remove legacy interfaces only after zero remaining supported callers and a documented compatibility release decision.

## Acceptance evidence

For each gate record commit, command, target, feature set, lockfile digest, output digest, pass/fail and reviewer. Run cargo check --workspace --locked, cargo test --workspace --locked and applicable clippy checks only after a usable checkout and toolchain are available. Fail closed on unresolved ownership, missing consumer evidence, dependency cycles or monetary divergence. Roll back code changes by reverting the migration batch, not by rewriting financial records.

## Register continuity

This supplements the existing OVL-001–300, CO-01–20, DA-01–36 and FC-001–487 registers without renumbering. Exact per-finding mapping and resolved graph inspection remain pending. See CONSUMER-MIGRATION.md, SOURCE-RECONCILIATION.md, PUBLIC-INTERFACE-CONTRACT.md and ADR-RECONCILIATION.md. No source changes or D4 promotion.


## Batch 73 dependency governance

Fresh manifests confirm root-only Common membership; resolved graph and feature matrix remain pending. See `assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md` relative to Common root.


## Batch 74 — build and release qualification

Lockfile v4 exists at pinned commit; require locked metadata and check, toolchain qualification and reviewed resolution diff. See assurance/BUILD-RELEASE-QUALIFICATION.md.


## Batch 121 — Package allocation proposal

See `assurance/CANONICAL-PACKAGE-ALLOCATION.md` for all 487 path allocations and fourteen unregistered numerical proposals. Retain one vimbai_common package with internal modules pending explicit approval; no new Cargo dependencies, canonical IDs or edges. G1 remains open.


## Batch 190 — Repository baseline

See `common/rust/crates/common/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md`. Refreshed HEAD 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; Common manifest and root blobs unchanged from prior pinned baseline. Complete tree, resolved graph, consumer inventory and Rust baseline execution remain outstanding. No admission or source edits.


## Batch 192 — Static workspace baseline

See `common/rust/crates/common/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md` for fresh pinned manifest and lockfile evidence, 452 package records and 63 direct lockfile reverse references. FC-402 and G1/G3/G5 remain open pending resolved Cargo metadata, consumer manifests/imports and executed Rust verification. No dependency admission or source change.


## Batch 193 — consumer manifest qualification

19 of 63 lockfile consumer records matched to retrieved manifests; 44 remain. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md` for pinned blobs, proposed migration reviews and acceptance evidence. Source imports, Cargo resolution and Rust execution remain pending. No admission.


## Batch 194 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 27/63, 36 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md` for individual evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 195 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 35/63, 28 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 196 - business consumer manifests

Seven additional pinned manifests inspected; cumulative 42/63, 21 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 197 — Platform consumer manifests

Seven additional pinned manifests inspected and matched to lockfile identities; cumulative 49/63, 14 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md` for individual blob evidence, ownership and acceptance specifications. No source import qualification, Cargo execution, migration or gate closure.


## Batch 198 — additional consumer qualification

Seven manifests matched to lockfile package identities; cumulative 56/63. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md`. Documents and Automation Hands paths corrected using workspace evidence; Common alias `common` must be included in import inventory. Source and runtime qualification remain open.


## Batch 199 — final consumer manifests

Seven remaining consumer manifests inspected at pinned commit; see `common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md`. Financial Integrity uses a development dependency; API, Sync and Worker use alias `common`. Source imports, Cargo resolution and migration remain open. No gate closure.


## Batch 200 - Collective consumer identity reconciliation

All 63 archived manifest records match the lockfile identity register exactly once after heading normalization. Three fresh crate roots inspected; no explicit Common token matches in those roots. Source-level qualification remains open. See assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md. No gate closed.
