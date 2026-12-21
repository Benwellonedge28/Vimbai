# Generated catalogue and owners

Pinned source: [rust/xtask/src/catalog.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/catalog.rs). Git blob `4f14935bd141d66b0fa3179dfa3ffa4664348feb`.

**Observed at the pin.** rows joins gateway declarations with ownership; rows_without_endpoints exposes unmapped coverage and write has check and regeneration modes.

**Implementation and preservation contract.** Preserve seeded metadata and deterministic outputs; check mode no changes or deletion; only explicit regeneration writes generated artifacts.

**Acceptance and floor.** Repeated generation stable; stale output and obsolete unowned artifact reported separately in check mode.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled implementation contract: Catalog source evidence

### Ownership

This file owns scoped contract and observable outcome at struct Row.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Check full authorized history before qualifying; incomplete history cannot certify legacy absence or claim generated catalogue is current. Pinned source observation: Generated route catalogue depends on historical retired-service inputs.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Catalog source evidence
   ↓
Caller or reviewer of the scoped result
~~~

### Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

### Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers. Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

### Testing

**Proposed; NotRun.** GW11 (NotRun): Discovery advertises schema but required feature owner not healthy or entitled Expected: Registered is not operationally eligible; no privileged action.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.

 
# Ownership

This file owns the proposed coordinated decomposition and existing public compatibility boundary for `rust/xtask/src/catalog.rs`; it preserves the preceding design bytes. The current [flat source](catalog.rs) SHA-256 `efb774386fb615f46a3ece6017e328741ddbffb48f5d68da17c46003fdaccf55` remains active. [Master proposal](../../../catalog/CATALOG-DESIGN.md#L2409) (lines 2409–2431) explicitly names future child paths; Row, repo_root, ported_names, rows, rows_without_endpoints, catalog_text, domain_texts, readme_text, write. 10 child contracts are documented, with exact identities below. The design does not authorize implementation migration.

- [`rust/xtask/src/catalog/sources.rs.md`](catalog/sources.rs.md) SHA-256 `67856049431c37e5bca54d4a240107eeb26c0a35552ebb8a3513831e20194099`
- [`rust/xtask/src/catalog/model.rs.md`](catalog/model.rs.md) SHA-256 `63f9487c9f748b00624f4eeba0db376b43b9d7e4554cb0df0d4334811fe04de5`
- [`rust/xtask/src/catalog/ownership.rs.md`](catalog/ownership.rs.md) SHA-256 `e4defe1cf0395e6bc6e507de60730b300fef71c640a8689b77dd2eef4c565c12`
- [`rust/xtask/src/catalog/normalisation.rs.md`](catalog/normalisation.rs.md) SHA-256 `103a0a485c074f4ec1c2526466a7a977407dadcf627d455ceaf1ff5a7d4cc9c7`
- [`rust/xtask/src/catalog/reconciliation.rs.md`](catalog/reconciliation.rs.md) SHA-256 `775b3b379ae360039a6e901e8893b56923f7a64bc8d8034c3056e15e04357a4f`
- [`rust/xtask/src/catalog/validation.rs.md`](catalog/validation.rs.md) SHA-256 `f5f46dcf3abf3dcdee987e01e0c0754ecabf61a6c6d457b3496d48d25a0bfdfd`
- [`rust/xtask/src/catalog/generation.rs.md`](catalog/generation.rs.md) SHA-256 `8e7ffa546c2659ef4216f1409b90d89a0609a854d79b7a209e8e5c1d63c9459d`
- [`rust/xtask/src/catalog/projections.rs.md`](catalog/projections.rs.md) SHA-256 `f21ff78e6752d5fd7a430ab1b969bf81050859f2bffba353d033ecb86135f5e9`
- [`rust/xtask/src/catalog/compatibility.rs.md`](catalog/compatibility.rs.md) SHA-256 `931edbc0fccc6d919fd5e4c02e8aafc2d8322b4e0769b5656fdfe5abb754eb7e`
- [`rust/xtask/src/catalog/publication.rs.md`](catalog/publication.rs.md) SHA-256 `046956ce5eda27c0d96fd2c7e163f5d0f01ff04a0d4e8ffabfdb1ca481d158ef`

# Does not own

This document does not own a competing active `mod.rs`, automatic test registration, source moves, actual publishing, live migration, deployment decisions or declarations of runtime success. Any eventual source refactor must coordinate the flat root and new paths in one reviewed implementation change while preserving the existing public behavior and test entry point.

# Invariants

Only one active source root and one authoritative implementation/test entry point exist. The original document bytes and source are preserved. Each planned child is identified by exact path, scope and digest. Prior approval of a design does not establish future runtime acceptance. Retain all public signatures and current test identities until the coordinated compatibility run proves parity.

# Integration

```text
existing catalog flat source and existing caller / test fixture
    ↓
future coordinated leaf contracts (design-only)
    ↓
one preserved public interface / registered test harness
```

# Scalability

No semantic limit is imposed on legitimate scoped fixture records and child references. Explicit budgets bound staging, comparison and cancellation; incomplete work cannot qualify migration.

# Determinism

Pin original source digest, exact child design digests, consumer fixture inputs and expected output; preserve existing semantic ordering and recorded compatibility expectations. Change of any input requires new evidence.

# Resource safety

Future Safe Rust and isolated test fixtures; preserve source, old docs and prior complete state. No network, live store or active repository writes are performed by these contracts.

# Errors

A missing child, source drift, duplicate active root, changed public behavior, incomplete harness registration or missing acceptance evidence leaves migration unqualified. Report the discrepancy and retain original scope.

# Serialization

Record exact source and child hashes, versioned original public-interface references, fixture IDs and distinct NotRun/Blocked/Fail/Pass outcomes. Preserve original bytes, status and original operation identity. Do not infer operational commitment.

# Testing

**Proposed; NotRun.** MIG145-catalog-root: compare a complete manifest of the 10 exact child contracts to a candidate missing only `rust/xtask/src/catalog/publication.rs.md`; report incomplete closure. Even when restored, candidate source/public interface and test harness parity must be validated with the same pinned original fixtures before any actual migration. Existing source and predecessor document SHA-256 `2788d86566cdc877373109a5c0a5a41b17ceef8103e08e6839f90df1b636c096` are retained.
