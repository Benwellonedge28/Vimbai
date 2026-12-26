# Payment-discount optimization model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which invoices to pay early for the discount. Address `payment-optimization`.

| Rule | Where it is tested |
| --- | --- |
| A discount is taken when it earns more in a year than money costs. The rule was the other way round | `a_discount_that_earns_more_than_money_costs_is_taken` |
| `cost_of_money` can be sent; it is 20% otherwise | `what_money_costs_can_be_sent` |
| The same cash is used once, for the best discount first | `the_same_cash_is_used_once_and_for_the_best_discount` |
| A discount above the amount is refused | `a_discount_above_the_amount_is_refused` |
| Totals are exact, and without a discount there is no part of it | `a_portfolio_of_huge_invoices_totals_exactly`, `no_payments_is_no_division` |

Pinned source: [rust/crates/calculations/treasury_fx/src/payment_optimization.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/payment_optimization.rs). Git blob `3b99e7a4c9a16c6dda399c370fb576949efc1791`.

**Observed at the pin.** evaluate uses Money and tests annualized cost below20 percent plus cash available; forgone opportunity remains in available discount total.

**Implementation and preservation contract.** Preserve arithmetic and boundary labels; recommended date is not payment, scheduling or verified cash.

**Acceptance and floor.** Compare below/equal20 percent, insufficient available cash and denominator guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/payment_optimization.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/payment_optimization.rs). Start at the pinned review anchor **fn text_of**, line 15; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/treasury_fx/src/payment_optimization.rs:79` (`pub fn evaluate(payload: &Value) -> Result<Value, String> {`): The module exposes a payment-related calculation over a caller-supplied value payload, returning a result rather than an external payment receipt.

Revision 56 source observation at 2187ba166dcc (blob 3b99e7a4c9a16c6dda399c370fb576949efc1791): Public evaluate accepts a calculation payload.

Proposed qualified behavior: Use only bounded planning inputs; output estimated cost/cash need with provenance and never authorize, submit or settle payment.

Revision 28 source observation at 2187ba166dcc (blob 3b99e7a4c9a16c6dda399c370fb576949efc1791): The pinned function evaluates submitted inputs; it provides no independent settlement event.

Proposed protected behavior: Estimate costs only for qualified currency and fee terms, with approved schedule assumptions. Recommendations never move funds, queue execution, or create an Accounting effect. Refuse unqualified account balances.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep scenario inputs and calculated result identity independent from independently observed cash and settlement references; calculation cannot supply an executed payment status.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/payment_optimization.rs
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

Protected representation: Separate comparison outcomes, expense estimates, eligibility and input evidence without sensitive beneficiary information.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Use an isolated mock evaluation with declared hypothetical input and no observed settlement record; record calculated result reference separately and mark external payment state unobserved.

Proposed acceptance IDs LQX09, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TR03, TR04, TR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0853 · rust/crates/calculations/treasury_fx/src/payment_optimization.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/payment_optimization.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/payment_optimization.rs.md)

Source Git blob: 3b99e7a4c9a16c6dda399c370fb576949efc1791. Companion SHA-256: 105c2c21c52a085f098c10f4b17a94b8a957fa613c512affa7deaeaef611e1ac.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn text_of, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/payment_optimization.rs#L15)
- [struct Decision, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/payment_optimization.rs#L20)
- [fn decide, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/payment_optimization.rs#L26)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
