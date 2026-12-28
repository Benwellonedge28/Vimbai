# Substantive testing misstatement projection

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a sample says about a whole account. Address `substantive-testing`.

| Rule | Where it is tested |
| --- | --- |
| The misstatement grows by the number of items over the number tested | `the_projection_uses_the_count_ratio` |
| From a tenth of the threshold the account is qualified | `a_projection_past_a_tenth_of_the_threshold_qualifies_the_account` |
| Large amounts are exact | `large_balances_accumulate_exactly` |
| Without a sample, or without a population, there is no conclusion | `nothing_tested_is_no_conclusion` |
| The threshold is needed. An exception whose amount was not sent shows null, since 2026-12-27 | the tests of this file |

Open, for the owner: a tenth of the threshold is strict; the usual limit is the threshold itself.

Pinned source: [rust/crates/calculations/advisory/src/substantive_testing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/substantive_testing.rs). Git blob `c25c34127e4550a9077d933a87e03837e16689cf`.

**Observed at the pin.** evaluate returns JSON Result and accumulates decimal misstatements, projects by population/sample, with legacy qualified outcome threshold at tenth of configured amount.

**Implementation and preservation contract.** Preserve labels and missing sample behavior without claiming an actual audit opinion or adjusting balances.

**Acceptance and floor.** 10 items over sample4 gives factor2.5; exact large-value sum and threshold-tenth boundaries, missing sample case.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/advisory/src/substantive_testing.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/substantive_testing.rs). Start at the pinned review anchor **const TESTS_PERFORMED**, line 18; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/advisory/src/substantive_testing.rs:30` (`pub fn evaluate(payload: &Value) -> Result<Value, String> {`): The module exposes a result-bearing evaluation function that accepts a value payload.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve invalid or incomplete input as a distinct result state instead of fabricating a numerical evaluation for absent population records.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/advisory/src/substantive_testing.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Provide mock complete population and incomplete population with missing item identity; proposed fixture returns qualified calculated result only for complete declared inputs.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0671 · rust/crates/calculations/advisory/src/substantive_testing.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/substantive_testing.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/substantive_testing.rs.md)

Source Git blob: c25c34127e4550a9077d933a87e03837e16689cf. Companion SHA-256: 73dbd7cdbe3f23956662d3a3a6b752dc20762f739e6288b36585acb94e478c3c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/Cargo.toml): vimbai_advisory. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const TESTS_PERFORMED, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/substantive_testing.rs#L18)
- [fn evaluate, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/substantive_testing.rs#L30)
- [mod tests, L92](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/substantive_testing.rs#L92)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
