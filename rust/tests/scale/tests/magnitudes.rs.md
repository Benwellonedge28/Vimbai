# Exact large-number scale tests

Pinned source: [rust/tests/scale/tests/magnitudes.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/scale/tests/magnitudes.rs). Git blob `4bed04b8bf5babd08b9f29bdbabf18c1990febd7`.

**Observed at the pin.** Tests 40-digit store round-trip, 10,000 30-digit sums, exact journal balance and 1,000-part allocation conservation.

**Implementation and preservation contract.** Keep string/decimal evidence and no float conversion; not proof of unlimited resources or all adapters.

**Acceptance and floor.** Verify exact preserved strings, conservation and neither lost cent nor imbalanced residual at the named scale.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/tests/scale/tests/magnitudes.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/magnitudes.rs). Start at the pinned review anchor **fn an_amount_with_forty_digits_is_stored_and_read_back_unchanged**, line 15; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/tests/scale/tests/magnitudes.rs:92` (`fn splitting_a_thirty_digit_amount_across_a_thousand_parts_loses_nothing() {`): The magnitude fixture explicitly exercises conservation over a synthetic thirty-digit split scenario.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain original exact amount and each part identity in fixture evidence; equality of rounded display strings cannot replace exact conservation assertion.

# Integration

```text
qualified upstream component input
   ↓
rust/tests/scale/tests/magnitudes.rs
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

File-specific proposed acceptance (NotRun): Given mock split fixture with two exact representations sharing rounded display but one differing low-order digit, assert exact recombination detects mismatch.

A missing fixture is NotRun or Blocked, never a passing test. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1707 · rust/tests/scale/tests/magnitudes.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/magnitudes.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/magnitudes.rs.md)

Source Git blob: 4bed04b8bf5babd08b9f29bdbabf18c1990febd7. Companion SHA-256: 74324f4a46589e61203f19e66a71bae22583e7f3f9138a3fed10ae983ca9e95e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/Cargo.toml): vimbai_scale. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn an_amount_with_forty_digits_is_stored_and_read_back_unchanged, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/magnitudes.rs#L15)
- [fn ten_thousand_thirty_digit_amounts_total_exactly, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/magnitudes.rs#L37)
- [fn a_set_that_balances_at_thirty_digits_balances, L68](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/tests/scale/tests/magnitudes.rs#L68)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
