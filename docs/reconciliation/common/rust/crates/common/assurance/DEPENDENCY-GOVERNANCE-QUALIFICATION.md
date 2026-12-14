# Dependency governance and modularity qualification — Batch 73

Status: proposed design; no new admitted FC paths or dependency edges.

## Source evidence
Pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Freshly retrieved `rust/Cargo.toml` blob `b509c6f4df352a5d178b678eb7affce1419792e9` and `rust/crates/common/Cargo.toml` blob `e18af7884027933ae32f74721af173324037c3f8`. Resolver 2, edition 2021; root Common directly depends on serde, serde_json and bigdecimal. No explicit Common features or separate specialist workspace members. Manifest evidence is not a resolved graph.

## Contracts

### DG-01 — Dependency direction

Requirement: Foundations cannot import domains, runtime, adapters or ledger.

Failure: Reject forbidden resolved edges, including dev/build edges unless explicitly isolated.

Acceptance: Inspect cargo metadata for every supported target.

### DG-02 — Root facade

Requirement: Keep existing vimbai_common compatibility surface; do not let specialist crates depend on a facade that reexports them.

Failure: Reject cycles; extract minimal primitives only after ownership approval.

Acceptance: Compile legacy consumers and verify acyclic graph.

### DG-03 — Workspace admission

Requirement: Register specialist packages only with manifest, owner, tests and approved edges.

Failure: Unregistered designs remain proposed.

Acceptance: Compare workspace membership with approved inventory.

### DG-04 — Feature isolation

Requirement: Optional capabilities must not alter exact arithmetic or security invariants.

Failure: Reject incompatible combinations explicitly.

Acceptance: Test default, minimal and supported feature sets.

### DG-05 — Dependency provenance

Requirement: Review source, license, advisories and lockfile changes for external dependencies.

Failure: Quarantine unapproved additions.

Acceptance: Reproduce locked builds and inspect dependency diff.

### DG-06 — Public API stability

Requirement: Version semantic changes as well as Rust signatures.

Failure: Do not silently reinterpret old inputs.

Acceptance: Run compatibility fixtures and consumer compile checks.

### DG-07 — Ownership isolation

Requirement: One authority per primitive; adapters translate rather than duplicate.

Failure: Reject competing monetary or ledger authorities.

Acceptance: Review exports and consumer calls against ownership register.

### DG-08 — Target isolation

Requirement: Keep platform-specific facilities outside portable numerical foundations.

Failure: Unsupported targets fail explicitly.

Acceptance: Build supported mobile/server targets with declared features.

### DG-09 — Build isolation

Requirement: Build scripts and proc macros are separately reviewed supply-chain surfaces.

Failure: No unapproved network or environment-dependent generated semantics.

Acceptance: Compare clean build artifacts and generated reference digests.

### DG-10 — Migration

Requirement: Migrate consumers incrementally with explicit compatibility shims.

Failure: Rollback preserves prior semantics and historical evidence.

Acceptance: Compare old/new fixtures and dependency graph.

### DG-11 — Dependency budgets

Requirement: Measure compile time, binary size and transitive dependency growth per target.

Failure: Escalate budget breaches rather than silently remove guarantees.

Acceptance: Record baseline and approved deployment budgets.

### DG-12 — Independent governance

Requirement: Require resolved graph evidence and owner review before readiness promotion.

Failure: Missing evidence blocks promotion.

Acceptance: Independent reviewer reproduces graph and qualification results.

## Specialist ownership review

Each row is a boundary constraint, not an admitted dependency edge.

| Foundation | Isolation rule |
|---|---|
| currency | Denomination, not posting |
| units | Dimensions, not inventory |
| calendar | Temporal conventions, not scheduling |
| jurisdiction | Authority metadata, not authorization |
| standards | Edition metadata, not accounting decisions |
| classification | Taxonomies, not domain workflow |
| commodities | Reference definitions, not inventory |
| internationalisation | Presentation, not canonical identity |
| financial_instruments | Terms, not settlement execution |
| contracts | Obligation semantics, not enforcement |
| economic_events | Occurrence semantics, not ledger replay |
| market_data | Observations, not network ingestion |
| valuation | Measurement, not posting |
| financial_math | Models, not investment workflow |
| statistics | Estimators, not analytics orchestration |
| actuarial | Contingent models, not insurance administration |

## Qualification procedure
Run `cargo metadata --locked --format-version 1` for supported feature/target configurations; inspect normal, build and dev edges separately, compute strongly connected components, compare approved edge inventory, then run locked workspace checks and consumer tests. Record commit, lockfile digest, target, features, toolchain and reviewer. Do not infer graph completeness from manifest membership. No commands executed in this batch.


## Batch 74 — build and release qualification

BR-03/06/07 require resolved feature graph, SBOM and dependency policy before package admission. See assurance/BUILD-RELEASE-QUALIFICATION.md.


## Batch 97 — Dependency graph qualification
Reconstructed 573 provisional edges across 487 canonical contracts; 0 nodes remain after topological elimination. See Common assurance `DEPENDENCY-GRAPH-QUALIFICATION.md` for edge register and admission rules. Fresh workspace manifest confirms only root Common membership. No actual Cargo graph or executable verification; 187 incomplete contracts unchanged.
