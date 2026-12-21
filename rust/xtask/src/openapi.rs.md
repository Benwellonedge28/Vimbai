# Generated OpenAPI address inventory

Pinned source: [rust/xtask/src/openapi.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/openapi.rs). Git blob `2e9d86b77f6d8cfd2708c1f12898cabef9f4ca20`.

**Observed at the pin.** expected derives generated per-domain specs for addresses not covered by handwritten service docs; stale and problems check coverage and uniqueness.

**Implementation and preservation contract.** Protect handwritten schemas and evidence warnings; generated paths/methods are not runtime response qualification. Write only in explicit generation mode.

**Acceptance and floor.** Orphan, duplicate, absent domain and undocumented route tested separately; regenerated output repeatable.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/openapi.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/openapi.rs). Start at the pinned review anchor **const SERVICE_DIR**, line 34; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/openapi.rs:104` (`pub fn documented_paths(text: &str) -> BTreeSet<String> {`): The OpenAPI checker extracts documented path shapes into a set.

Revision 51 source observation at 2187ba166dcc (blob 2e9d86b77f6d8cfd2708c1f12898cabef9f4ca20): OpenAPI verification is separate from gateway and catalog checks.

Proposed readiness behavior: Require exact operation verb/version/binding, and don't infer auth coverage from recipe shape.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain typed method and owner references alongside documented path identity; one path cannot stand for all method contracts.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/openapi.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Give a mock OpenAPI path documented for GET only and published GET plus POST; report POST contract unavailable while preserving GET mapping.

Proposed acceptance IDs GW01, GW12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1728 · rust/xtask/src/openapi.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/openapi.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/openapi.rs.md)

Source Git blob: 2e9d86b77f6d8cfd2708c1f12898cabef9f4ca20. Companion SHA-256: 0403e0af90ddb109b351c12a5952ebcaf0bd59e4b819b42304c97f1174e10a01.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const SERVICE_DIR, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/openapi.rs#L34)
- [const DOMAIN_DIR, L36](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/openapi.rs#L36)
- [type Route, L42](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/openapi.rs#L42)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

 
# Ownership

This file owns the proposed coordinated decomposition and existing public compatibility boundary for `rust/xtask/src/openapi.rs`; it preserves the preceding design bytes. The current [flat source](openapi.rs) SHA-256 `a0479a66077bd9cddf6ba166a9b40da32b48adaea8692d27cf29fa11172323c4` remains active. [Master proposal](../../../contracts/CONTRACTS-DESIGN.md#L2152) (lines 2152–2183) explicitly names future child paths; SERVICE_DIR, DOMAIN_DIR, Route, UNATTRIBUTED, prefix_of, documented_paths, expected, write, stale, problems, root. 9 child contracts are documented, with exact identities below. The design does not authorize implementation migration.

- [`rust/xtask/src/openapi/model.rs.md`](openapi/model.rs.md) SHA-256 `6d553d2e77114b3352b6fd44b05e9c9b57d6b7bb04dcf82998538bb81e9810fb`
- [`rust/xtask/src/openapi/discovery.rs.md`](openapi/discovery.rs.md) SHA-256 `dc465e88d154cfb2464b161cc7321f91d0a3a2bddfc71963bc805ff836afd25c`
- [`rust/xtask/src/openapi/attribution.rs.md`](openapi/attribution.rs.md) SHA-256 `08bb351112c1ec7daba8107e9d554b26f8405ed0f0515cd623ed695d4f311dce`
- [`rust/xtask/src/openapi/normalisation.rs.md`](openapi/normalisation.rs.md) SHA-256 `2b45c0dfdd90179eb4bea05c971ade5fd93c7e9b717ca7fcb682571162a63c51`
- [`rust/xtask/src/openapi/composition.rs.md`](openapi/composition.rs.md) SHA-256 `36b7baf786be02b7e98bc80b7dbab6d56c37aac00793ad5973c0150ecbc77686`
- [`rust/xtask/src/openapi/generation.rs.md`](openapi/generation.rs.md) SHA-256 `b019850c394322e9f0acf540b4e165850a1a83f41904f92440655eb97cf07ffa`
- [`rust/xtask/src/openapi/validation.rs.md`](openapi/validation.rs.md) SHA-256 `563df8ad46c681f2337058fc90487fa43ea919b8c56a506749180342bbeee1b6`
- [`rust/xtask/src/openapi/reconciliation.rs.md`](openapi/reconciliation.rs.md) SHA-256 `7c61e19d4814863f8829bc29fdcf4c86ed152e6771c0882a6fe76aa97c07a222`
- [`rust/xtask/src/openapi/publication.rs.md`](openapi/publication.rs.md) SHA-256 `f1af417935a13e8b0d14a295652c02f0dee6206e7a267d45c6cb088a6c58fc0d`

# Does not own

This document does not own a competing active `mod.rs`, automatic test registration, source moves, actual publishing, live migration, deployment decisions or declarations of runtime success. Any eventual source refactor must coordinate the flat root and new paths in one reviewed implementation change while preserving the existing public behavior and test entry point.

# Invariants

Only one active source root and one authoritative implementation/test entry point exist. The original document bytes and source are preserved. Each planned child is identified by exact path, scope and digest. Prior approval of a design does not establish future runtime acceptance. Retain all public signatures and current test identities until the coordinated compatibility run proves parity.

# Integration

```text
existing openapi flat source and existing caller / test fixture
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

**Proposed; NotRun.** MIG145-openapi-root: compare a complete manifest of the 9 exact child contracts to a candidate missing only `rust/xtask/src/openapi/publication.rs.md`; report incomplete closure. Even when restored, candidate source/public interface and test harness parity must be validated with the same pinned original fixtures before any actual migration. Existing source and predecessor document SHA-256 `690be869be03d51c04d845e3ebeba244c726a4229ff7a07f4c29309f55a97c43` are retained.
