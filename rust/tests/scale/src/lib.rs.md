# Shared exact arithmetic and concurrent test helpers

Pinned source: [rust/tests/scale/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/scale/src/lib.rs). Git blob `b6df31014443999f95d808e10dfe96ba465b5a90`.

**Observed at the pin.** total sums Common Money; big_amount generates high-digit test values; expense and concurrent_writers set up writer fixtures.

**Implementation and preservation contract.** Maintain pure exact accumulation, bounded fixture concurrency and reusable helpers; test fixture is not evidence of production throughput or posting by itself.

**Acceptance and floor.** Exact large totals; requested number of synthetic writers complete with all outcomes collected; no binary float on amount path.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/tests/scale/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/src/lib.rs). Start at the pinned review anchor **fn total**, line 21; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/tests/scale/src/lib.rs:29` (`pub fn big_amount(digits: usize, offset: u64) -> Money {`): The scale support library defines a synthetic amount generator parameterized by digits and offset.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Generated test amount preserves exact source parameter identity and numeric representation, distinguishing requested magnitude from actual observed test outcome.

# Integration

```text
qualified upstream component input
   ↓
rust/tests/scale/src/lib.rs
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

File-specific proposed acceptance (NotRun): Create mock synthetic amounts of 12 and 20 digits with distinct generator parameters; fixture metadata preserves both exact inputs and does not assert storage roundtrip occurred.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1705 · rust/tests/scale/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/src/lib.rs.md)

Source Git blob: b6df31014443999f95d808e10dfe96ba465b5a90. Companion SHA-256: 99b0ab6f18b16bc07f3cef916c7d98dd7214ef15cedfc94682ca9b864b8ca716.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/Cargo.toml): vimbai_scale. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn total, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/src/lib.rs#L21)
- [fn big_amount, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/src/lib.rs#L29)
- [fn expense, L36](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/src/lib.rs#L36)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
