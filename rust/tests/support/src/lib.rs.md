# Isolated Postgres test schema support

Pinned source: [rust/tests/support/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/support/src/lib.rs). Git blob `330ed0d863162aac2f7be5b630e1d0070397d82f`.

**Observed at the pin.** TestSchema provisions unique disposable schema, bounds setup retries, drops on scope exit; environment-based dependency can result in skip.

**Implementation and preservation contract.** Never target production; distinguish environment absence/setup failure from executed Pass. Test credential values are not permit to disclose or reuse secrets.

**Acceptance and floor.** No configured server yields no live proof; two test schemas isolated; failure before test or teardown recorded distinctly.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/tests/support/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/src/lib.rs). Start at the pinned review anchor **const ATTEMPTS**, line 18; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/tests/support/src/lib.rs:24` (`pub struct TestSchema {`): The common test support declares a named test schema record independently of observed case outcome.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Fixture report preserves test schema identity and associated execution context separately from actual observed assertions, avoiding reuse of prior run evidence for a new schema.

# Integration

```text
qualified upstream component input
   ↓
rust/tests/support/src/lib.rs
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

File-specific proposed acceptance (NotRun): Provide mock schema S1 with previous completed case and S2 newly declared with no result; preserve S1 evidence and S2 NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1709 · rust/tests/support/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/src/lib.rs.md)

Source Git blob: 330ed0d863162aac2f7be5b630e1d0070397d82f. Companion SHA-256: 731e7eaed35b8062ceef5337e270b8a5eae429895aaa47b97f6c9a0a7cb9b9e7.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/Cargo.toml): vimbai_test_support. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [const ATTEMPTS, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/src/lib.rs#L18)
- [const FIRST_WAIT, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/src/lib.rs#L21)
- [struct TestSchema, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/support/src/lib.rs#L24)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
