# Concurrent writers and Book separation tests

Pinned source: [rust/tests/scale/tests/concurrency.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/scale/tests/concurrency.rs). Git blob `6c960b4e772d7368c38017388d0ada24e2b56dc6`.

**Observed at the pin.** Tests 16/100 writers, exact sums, Book isolation, and intact 30-digit amounts under concurrency.

**Implementation and preservation contract.** Keep cardinality, barriers and independent tenant observations; distinguish losslessness from latency/throughput benchmarking.

**Acceptance and floor.** Assert precise expected receipt count and exact aggregate; other Book sees none, and high-digit values survive.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/tests/scale/tests/concurrency.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/concurrency.rs). Start at the pinned review anchor **fn sixteen_writers_on_one_book_lose_nothing**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/tests/scale/tests/concurrency.rs:36` (`fn concurrent_writers_produce_an_exact_total() {`): The existing suite explicitly names concurrent writers and an exact resulting total as a synthetic test case.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Record fixture writer count, exact unique operation identities and independently observed total separately; aggregate equality alone cannot establish operation coverage.

# Integration

```text
qualified upstream component input
   ↓
rust/tests/scale/tests/concurrency.rs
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

File-specific proposed acceptance (NotRun): Mock writer test has matching aggregate but one repeated and one missing operation identity; result records amount agreement but operation-coverage check fails.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1706 · rust/tests/scale/tests/concurrency.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/concurrency.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/concurrency.rs.md)

Source Git blob: 6c960b4e772d7368c38017388d0ada24e2b56dc6. Companion SHA-256: 12ad4f1e376dedc9403787941619e348c3abfdc0a07d9b5bca8f134b296b80b8.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/Cargo.toml): vimbai_scale. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn sixteen_writers_on_one_book_lose_nothing, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/concurrency.rs#L16)
- [fn a_hundred_writers_on_one_book_lose_nothing, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/concurrency.rs#L27)
- [fn concurrent_writers_produce_an_exact_total, L36](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/concurrency.rs#L36)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
