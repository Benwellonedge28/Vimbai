# README and roadmap fact checks

## As built, 2026-12-27

`roadmap_omissions` was added. The rest of the file is as described below.

| Rule | Where tested |
| --- | --- |
| Part two of `docs/ROADMAP.md` names every crate and every folder with a master design | `the_roadmap_says_when_every_part_is_built` in `rust/xtask/tests/repository_rules.rs` |
| A part named only in part one, the finished plan, is reported. Outside `rust/` one name covers the folders under it | `a_part_the_roadmap_leaves_out_is_reported` in `rust/xtask/tests/repository_rules.rs` |

Pinned source: [rust/xtask/src/readme.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/readme.rs). Git blob `6c653d8ba8113d77a92904bcb23ac34bc7f5ec6c`.

**Observed at the pin.** readme_claims compares routed-service count and ADR references; roadmap_claims checks supported structured facts.

**Implementation and preservation contract.** Read-only mechanical validation must not imply arbitrary prose, runtime coverage or deployment claims are certified.

**Acceptance and floor.** Stale count, missing ADR and roadmap discrepancy yield independent findings and no edits.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/readme.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/readme.rs). Start at the pinned review anchor **fn readme_claims**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/readme.rs:89` (`pub fn cited_adrs(text: &str) -> Vec<String> {`): The documentation checker extracts referenced architecture decision records from document text.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Validate each cited decision identity against exact repository path and edition; missing decisions remain unresolved instead of silently mapping similar titles.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/readme.rs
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

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Check mock README with two cited ADR names, only first existing; preserve first reference and report second missing explicitly.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1733 · rust/xtask/src/readme.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/readme.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/readme.rs.md)

Source Git blob: 6c653d8ba8113d77a92904bcb23ac34bc7f5ec6c. Companion SHA-256: 23f284c9c5287246f512c8b8fa7f05c064ca04d5080000f35616145499b29749.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn readme_claims, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/readme.rs#L17)
- [fn routed_services, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/readme.rs#L27)
- [fn routed_surface_count, L38](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/readme.rs#L38)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
