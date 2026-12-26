# Exotic derivative approximations

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Options on an average, on the best price, with a fixed amount or with a barrier. Address `exotic-derivatives-price`. The formulas are those of Kemna and
Vorst, of Conze and Viswanathan, and of Reiner and Rubinstein. All expect that there is no dividend.

| Rule | Where it is tested |
| --- | --- |
| The best price is that of a sum over all prices, without the formula | `the_best_price_matches_a_sum_over_all_prices` |
| The barrier is that of a sum over all ends, for all sixteen cases, starting and stopping | `a_barrier_matches_a_sum_over_all_ends` |
| The average and the fixed amount | `an_average_and_a_fixed_amount_match_the_textbook` |
| The movements are those of the option itself | `the_movements_are_those_of_the_option_itself` |
| A rate of zero; a barrier that is touched already | `the_best_price_can_be_worked_out_without_a_rate`, `a_barrier_that_is_touched_already_leaves_the_usual_option` |
| What cannot be priced is refused by name | `what_cannot_be_priced_is_refused_by_name` |

Pinned source: [rust/crates/calculations/treasury_fx/src/exotics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/exotics.rs). Git blob `7109ad754531ae47b67de61f7e26734daed19a6d`.

**Observed at the pin.** price_derivative approximates Asian by scaled volatility/half tenor, lookback vanilla×1.5, binary via d2, barrier via probability; several Greeks remain vanilla.

**Implementation and preservation contract.** Preserve approximation limits and branch output, not independent pricing evidence or trade authority.

**Acceptance and floor.** Lookback 1.5× vanilla within fixture tolerance, Asian differs with same gamma, barrier below vanilla fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/exotics.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/exotics.rs). Start at the pinned review anchor **struct DerivativeRequest**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 7109ad754531ae47b67de61f7e26734daed19a6d): Pricing exposes an explicit error type.

Proposed qualified behavior: Bind instrument variant, parameter ranges and model revision; reject out-of-support or missing inputs, preserve compatibility result without asserting execution.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/treasury_fx/src/exotics.rs:46` (`pub model_used: String,`): The derivative result exposes a string identifying its calculation model.

Reconciliation rule: Preserve approximation model identity and edition on archived estimates, even if another model yields the same displayed figure.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/exotics.rs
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

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic model outputs of 10 retain distinct model editions and estimate labels; neither is represented as an executed trade.

Proposed acceptance IDs LQX07, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0842 · rust/crates/calculations/treasury_fx/src/exotics.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/exotics.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/exotics.rs.md)

Source Git blob: 7109ad754531ae47b67de61f7e26734daed19a6d. Companion SHA-256: 2d973abae624ca6a73167f6c8502bca4dedd05ec18ec14fec49d0f2f161321ff.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct DerivativeRequest, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/exotics.rs#L17)
- [struct DerivativeResult, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/exotics.rs#L37)
- [enum PricingError, L51](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/exotics.rs#L51)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
