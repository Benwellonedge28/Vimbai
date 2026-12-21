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
