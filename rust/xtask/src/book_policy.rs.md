# Book-owned policy checks

Pinned source: [rust/xtask/src/book_policy.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/book_policy.rs). Git blob `866c37014eb269771f05d450e91121b7488f7bba`.

**Observed at the pin.** check loads strict JSON, parses configured production roots with syn, tracks stale exceptions and compares progress fields both ways.

**Implementation and preservation contract.** Preserve explicit justified exemptions and progress compatibility; parser/rules/empty-scan failures are not clean results. Static scope is not runtime approval.

**Acceptance and floor.** Missing root, malformed rules, stale exception and separately added/missing response fields each fail appropriately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/xtask/src/book_policy.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/xtask/src/book_policy.rs#L99). The pinned static scan reports a listed default-source entry that did not correspond to a production source traversed.

Reconciliation rule: The checker report must retain unmatched configuration-reference findings and must not classify a missing source as a reviewed source or product feature.

File-specific proposed acceptance (NotRun): In an isolated synthetic source inventory, compare a configured filename present in the traversal with an absent filename; retain the absent-reference diagnostic independently of unrelated findings, and do not change repository source files.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/book_policy.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/book_policy.rs). Start at the pinned review anchor **const SOURCE_ROOTS**, line 16; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

## Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/book_policy.rs
   ↓
declared downstream component or operator
```

## Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

## Serialization

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

## Testing

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1712 · rust/xtask/src/book_policy.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/book_policy.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/book_policy.rs.md)

Source Git blob: 866c37014eb269771f05d450e91121b7488f7bba. Companion SHA-256: f00449541c05720722287ec5ddee9cc6d6719a643e41399d9f9186357ccc4499.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const SOURCE_ROOTS, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/book_policy.rs#L16)
- [const PROGRESS, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/book_policy.rs#L23)
- [const RULES, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/book_policy.rs#L24)

#### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
