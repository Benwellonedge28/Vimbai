# Canonical ageing bands

Pinned source: [rust/xtask/src/single_source.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/single_source.rs). Git blob `edabd5bf95818770de86e62eaa74bb15bb40dd6c`.

**Observed at the pin.** bands_declared_more_than_once scans Rust declarations against the canonical Accounting ageing source.

**Implementation and preservation contract.** Preserve canonical owner and separate static declaration duplicates from numerical parity across consumers.

**Acceptance and floor.** Canonical-only declaration passes; duplicated declaration outside owner reports; consumer cut boundary tests remain separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/single_source.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/single_source.rs). Start at the pinned review anchor **const AGEING**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/single_source.rs:17` (`pub fn bands_declared_more_than_once(root: &Path) -> Vec<String> {`): The static single-source checker identifies bands declared at more than one repository location.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Report all duplicate declaration paths distinctly without treating similarly named documents as a single authoritative source.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/single_source.rs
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

File-specific proposed acceptance (NotRun): Give mock declarations B1 in locations A and B with differing editions; duplicate finding names both and remains unresolved, with no source edits.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1739 · rust/xtask/src/single_source.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/single_source.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/single_source.rs.md)

Source Git blob: edabd5bf95818770de86e62eaa74bb15bb40dd6c. Companion SHA-256: b8d72d1ba0bcfc235ba0e9d071bc78ac43b2ee0875b426764c09766c34974bfa.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const AGEING, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/single_source.rs#L11)
- [fn bands_declared_more_than_once, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/single_source.rs#L17)
- [fn rust_files, L46](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/single_source.rs#L46)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
