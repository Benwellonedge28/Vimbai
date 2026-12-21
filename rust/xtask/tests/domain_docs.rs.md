# Domain doc coverage fixtures

Pinned source: [rust/xtask/tests/domain_docs.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/domain_docs.rs). Git blob `597dca898e57b342e9c8d235ae5dabcc66afa7f1`.

**Observed at the pin.** Tests keep one nonstub domain page per service, no duplicate domain ownership, nonempty scan and Payments POS-only wording.

**Implementation and preservation contract.** Preserve existing docs expectations; these checks do not claim complete implementation for every text assertion.

**Acceptance and floor.** Stub page, stale mapping, duplicate domain and missing POS-only policy wording yield findings.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/xtask/tests/domain_docs.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/domain_docs.rs). Start at the pinned review anchor **fn every_routed_service_has_one_page_and_no_page_is_stale**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/tests/domain_docs.rs:34` (`fn each_page_is_a_page_and_not_a_stub() {`): The domain-document suite explicitly rejects placeholder pages.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Extend fixture evidence to require identifiable owner path and observable scope rather than accepting nonempty text alone.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/tests/domain_docs.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Use one mock page with substantive owner contract and another nonempty page with no owner reference; report second incomplete without claiming runtime implementation.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1749 · rust/xtask/tests/domain_docs.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/domain_docs.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/domain_docs.rs.md)

Source Git blob: 597dca898e57b342e9c8d235ae5dabcc66afa7f1. Companion SHA-256: a9d264d42a412fd759d5e91ec932e4f6ec55b09b038fe8a31b0da44b13628751.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn every_routed_service_has_one_page_and_no_page_is_stale, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/domain_docs.rs#L11)
- [fn the_inventory_actually_has_something_to_check, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/domain_docs.rs#L22)
- [fn each_page_is_a_page_and_not_a_stub, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/tests/domain_docs.rs#L34)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
