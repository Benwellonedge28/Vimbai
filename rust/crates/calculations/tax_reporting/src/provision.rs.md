# Current and deferred provision model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The tax of this year and of later years. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Current tax, later tax and the use of earlier losses | `tax_provision_matches_the_service` |
| A year with a loss has no current tax and uses no earlier loss | `a_loss_making_year_uses_no_loss_allowance_and_no_current_tax` |

Pinned source: [rust/crates/calculations/tax_reporting/src/provision.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/provision.rs). Git blob `f12a7c50b0287fea7911c65d7784a0e29fe51b80`.

**Observed at the pin.** Adjusts pretax basis, tracks loss utilization and zero floor, separates deferred positions and valuation allowance.

**Implementation and preservation contract.** Keep distinction between position and expense, not authoritative tax rate or posted provision.

**Acceptance and floor.** Negative pretax with positive carryforward means no current amount and no utilization; allowance changes net deferred.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Preserve signed deferred reporting separate from payroll

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f12a7c50b0287fea7911c65d7784a0e29fe51b80`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tax reporting calculation authority

**Typed input and preconditions:** Basis revision, exact temporary differences, method and stated sign convention; pinned uses floating fields and distinct net/deferred allowance semantics..

**Required result:** Produce candidate with exact disclosed sign and single rounding policy under supported qualified mode.

**Failure/no-effect boundary:** No promotion to payroll liability, remittance or posted journal from model output.

**Acceptance cases (NotRun):**

- B115-18-A: Deductible difference case produces expected negative modeled deferred expense under stated test method.
- B115-18-B: Unknown policy or basis withholds qualified result and preserves historic model display.


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax_reporting/src/provision.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/provision.rs). Start at the pinned review anchor **struct TemporaryDifference**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob f12a7c50b0287fea7911c65d7784a0e29fe51b80): A dedicated provision request/result drives calculations.

Proposed qualified behavior: Pin cutoff, tax basis and accounting method, retain deferred/current differences; a calculation isn't an official assessment or posted liability.

Revision 48 source observation at 2187ba166dcc (blob f12a7c50b0287fea7911c65d7784a0e29fe51b80): Provision calculator consumes temporary differences.

Proposed protected behavior: Preserve exact tax and carrying bases and approved rate per difference; a modeled benefit is not recognized without Accounting evidence.

Revision 23 source observation at 2187ba166dcc (blob f12a7c50b0287fea7911c65d7784a0e29fe51b80): The compatibility calculator supplies a default statutory rate in its request defaults.

Proposed protected behavior: Require versioned tax base, accounting carrying amount, reversal period and approved valuation assumptions. Keep current tax and deferred measurement distinct; a balancing journal or forecast does not establish approved provision or filing.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/provision.rs:8` (`pub struct TemporaryDifference {`): Temporary difference stores book amount and tax amount independently and a textual type.

Reconciliation rule: Preserve the original recorded amounts, type and source revision in a draft; unknown type must not be silently treated as a confirmed category.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/provision.rs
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

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Record exact currency inputs, approved period rate evidence and treatment basis, independent of Accounting commit status.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic records share amounts but one has unknown type; the qualified output marks that input unresolved without editing its original label.

Proposed acceptance IDs TFX01, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TX01, TX11, TX17 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0831 · rust/crates/calculations/tax_reporting/src/provision.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/provision.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/provision.rs.md)

Source Git blob: f12a7c50b0287fea7911c65d7784a0e29fe51b80. Companion SHA-256: 4e0cef479c5af72c95dd584eed846229c065cc5ca659396429ec1b43ad09078a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct TemporaryDifference, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/provision.rs#L8)
- [fn new, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/provision.rs#L17)
- [fn difference, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/provision.rs#L31)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
