# Published route inventory and snapshot

Pinned source: [rust/xtask/src/published.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/published.rs). Git blob `0a6187dbe6775e853f6619618fdafdae059cbf0e`.

**Observed at the pin.** addresses, per_service, answers and overlaps compare method/path address identity; snapshot and write support deterministic generation/checking.

**Implementation and preservation contract.** Preserve generated snapshot semantics and duplicate detection. Check mode must not mutate; matching declared route is not live authorization or readiness.

**Acceptance and floor.** Nonmatching method, overlapping forwarding prefix and stale snapshot should be independent negative fixtures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/published.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/published.rs). Start at the pinned review anchor **struct Address**, line 21; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/published.rs:53` (`pub fn per_service(root: &Path) -> BTreeMap<String, Vec<Address>> {`): The published surface inventory groups declared addresses under service identity.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain per-service aliases and methods as independent compatibility obligations, not mere route string totals.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/published.rs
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

File-specific proposed acceptance (NotRun): Use mock services A and B with a shared path spelling but different methods; report both under original service identity with independent answer qualification.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1731 · rust/xtask/src/published.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/published.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/published.rs.md)

Source Git blob: 0a6187dbe6775e853f6619618fdafdae059cbf0e. Companion SHA-256: 44949bd224a4013c3ae9d729bd69536fa09cc1dc9387a0769c491dd3e90e1ab2.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Address, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/published.rs#L21)
- [fn written, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/published.rs#L28)
- [fn addresses, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/published.rs#L34)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
