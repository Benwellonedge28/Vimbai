# Book-owned chart vocabulary guard

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The file with the six legal changes of money in `vimbai_currency` is exempt from the check for account numbers, because 1000 is there the number of old units in a new one. The units crate is exempt too:
"3600" there is the seconds in an hour, and that crate cannot reach an account.

Pinned source: [rust/xtask/src/business_words.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/business_words.rs). Git blob `1cbebc46ca20471d91430919afe8aff924680ead`.

**Observed at the pin.** numbers_by_file detects numeric chart references with the starting chart and STILL_NUMBERED baseline distinguished.

**Implementation and preservation contract.** Keep the explicit starting-chart exception and exact tolerated counts; don't normalize arbitrary new chart IDs into defaults.

**Acceptance and floor.** Add one recognized hardcoded account outside chart; stale tolerance remains an actionable owner review and not an excuse to add more.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/business_words.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/business_words.rs). Start at the pinned review anchor **const THE_STARTING_CHART**, line 19; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/business_words.rs:61` (`pub fn numbers_by_file(root: &Path) -> Vec<(String, usize)> {`): The tooling scan counts numeric writes per source file independently of implementation runtime.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Preserve per-file count provenance and explicit scan coverage without conflating numerical occurrence with domain meaning.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/business_words.rs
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

File-specific proposed acceptance (NotRun): Scan fixture files A and B with equal counts but different paths; retain both records and report unscanned file C separately rather than count zero.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1714 · rust/xtask/src/business_words.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/business_words.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/business_words.rs.md)

Source Git blob: 1cbebc46ca20471d91430919afe8aff924680ead. Companion SHA-256: ca1907cc91151be4c9de08a446860bcf677eb7a3a3f251d5a9f337fc326fd53d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const THE_STARTING_CHART, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/business_words.rs#L19)
- [const STILL_NUMBERED, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/business_words.rs#L22)
- [fn numbers_by_file, L61](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/business_words.rs#L61)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
