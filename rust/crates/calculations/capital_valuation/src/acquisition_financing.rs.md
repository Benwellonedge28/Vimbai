# Financing structure compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `acquisition-financing-structure`.

| Rule | Where it is tested |
| --- | --- |
| Every percentage is of the price, and the lines come to all of it (B103-28-A) | `every_part_is_of_the_price_and_together_they_are_all_of_it` |
| The loans come to the debt, to the cent | `a_debt_that_does_not_split_evenly_loses_no_cent` |
| Own money, tax rate and earnings that were not sent are named | `what_nobody_sent_is_named_and_not_made_up` |
| What the buyer lacks, debt dearer than own money, and a heavy interest are said | `what_to_look_at` |
| A deal that cannot be is refused | `a_deal_that_cannot_be_is_refused` |

Pinned source: [rust/crates/calculations/capital_valuation/src/acquisition_financing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs). Git blob `d2b86dd9c860beb4e11647f337c179a63d9a5203`.

**Observed at the pin.** structure models 60/25/15 debt with base-rate margins 0/3/6 points; financing_options mixes fractional WACC for low/high with percent for chosen.

**Implementation and preservation contract.** Preserve per-field units in old API; explicit separate version to normalize units. No actual funding or legal terms.

**Acceptance and floor.** Debt100 apportions60/25/15; assert differing units and zero-deal guards.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Separate tranche percentages and basis

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d2b86dd9c860beb4e11647f337c179a63d9a5203`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns hypothetical capital stack, never credit approval.

**Typed input and preconditions:** Exact deal amount, debt/equity slices with stable TrancheIds, AmountBasis, cost fraction and approved scenario.

**Required result:** Require sum of debt slices and equity to equal total deal; any displayed funding percentage equals amount over declared basis. Distinguish debt suballocation from whole-deal share.

**Failure/no-effect boundary:** Legacy 15% equity display and residual actual equity are separate compatibility observations, not qualified stack. Missing amounts are not zero.

**Acceptance cases (NotRun):**

- B103-28-A: Deal 10m split debt 4m and equity 6m yields 40% and 60% on deal basis.
- B103-28-B: An equity row labeled 15% on deal basis but amount 6m is rejected for mismatch before producing advice.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/capital_valuation/src/acquisition_financing.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs). Start at the pinned review anchor **fn round2**, line 19; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/capital_valuation/src/acquisition_financing.rs:19` (`fn round2(`): The calculation module defines a two-decimal rounding helper separately from its modeled result fields.

Revision 58 source observation at 2187ba166dcc (blob d2b86dd9c860beb4e11647f337c179a63d9a5203): The module exposes structure calculation.

Proposed qualified behavior: Pin term and cash-flow versions and exact funding currency; candidate structure is not confirmed funding or a posted liability.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Represent raw basis and output display scale distinctly in a calculation result, and keep proposed values marked calculated rather than an acquired funding record.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/capital_valuation/src/acquisition_financing.rs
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

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two mock scenario requests with different raw inputs produce the same display string; retain original representations and both calculated provenance identities, no funding confirmation.

Proposed acceptance IDs ASR07, ASR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0689 · rust/crates/calculations/capital_valuation/src/acquisition_financing.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs.md)

Source Git blob: d2b86dd9c860beb4e11647f337c179a63d9a5203. Companion SHA-256: 42b555476135bcb41670ffe018829b558f81a95e3db623430c03f7a7b566d2ad.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/Cargo.toml): vimbai_capital_valuation. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs#L19)
- [fn round4, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs#L23)
- [fn number, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs#L27)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Check item/unit and authorized layer/currency provenance against exact owner snapshots. Verify whether effect is computation only or qualified movement; no inferred financial posting.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
