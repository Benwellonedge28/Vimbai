# Swap valuation models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What swaps are worth. Addresses `cross-currency-swap-value` and `swap-value`.

| Rule | Where it is tested |
| --- | --- |
| A swap in two currencies: the second is divided by the rate, and a part of a year has interest | `a_swap_in_two_currencies_is_worth_what_comes_in_less_what_goes_out` |
| What is held is signed; worths in different currencies are not added up | `what_is_held_in_each_currency_is_signed` |
| A pair without a rate, and a swap over more than a hundred years, are refused | `a_pair_without_a_rate_is_refused` |
| A swap that pays the fixed rate is worth the opposite of one that receives it. Monthly payments count | `a_swap_is_worth_the_difference_for_the_side_the_company_is_on` |
| Other words are refused | `a_swap_with_an_unknown_word_is_refused` |

Pinned source: [rust/crates/calculations/treasury_fx/src/derivatives.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/derivatives.rs). Git blob `c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983`.

**Observed at the pin.** value_cross_currency_swaps discounts two notionals using OIS or leg rate fallback, translates leg2; value_swaps fixed PV less floating using frequency periods.

**Implementation and preservation contract.** Retain float modeling and fallback labels; no execution, authoritative position or quote.

**Acceptance and floor.** Compare explicit OIS to blank, frequency branches, and equal fixed/floating modeled zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/derivatives.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/derivatives.rs). Start at the pinned review anchor **struct CrossCurrencySwap**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/treasury_fx/src/derivatives.rs:12` (`pub struct CrossCurrencySwap {`): The calculation module declares a typed cross-currency input record independently of computed outputs.

Revision 56 source observation at 2187ba166dcc (blob c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983): Valuation and currency exposure are distinct structures.

Proposed qualified behavior: Require both quote directions, currencies and effective calendars; mark missing leg or mixed cuts unavailable and attach no effect authorization.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve each input leg's original currency, amount source and dataset edition without combining nominal amounts or implying an instrument transaction executed.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/derivatives.rs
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

File-specific proposed acceptance (NotRun): Mock two input leg references with equal nominal amount but different currencies and no conversion source; preserve the separate representations and unresolved combined basis.

Proposed acceptance IDs LQX05, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0841 · rust/crates/calculations/treasury_fx/src/derivatives.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/derivatives.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/derivatives.rs.md)

Source Git blob: c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983. Companion SHA-256: 24d818432e98c1eb0aa69b2037e24f0d85d971ccf7b76053447b174375ea4e69.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct CrossCurrencySwap, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/derivatives.rs#L12)
- [struct CrossCurrencySwapRequest, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/derivatives.rs#L25)
- [struct CrossCurrencySwapValuation, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/derivatives.rs#L34)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
