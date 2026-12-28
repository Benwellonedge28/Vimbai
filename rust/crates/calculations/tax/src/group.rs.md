# Group loss and savings model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The tax of a group as one company. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Losses of one company lower the income of the group | `consolidation_offsets_losses` |
| A group with a loss pays nothing | `all_losses_means_zero_consolidated_income` |
| The saving is never below zero | `savings_never_negative` |

Nothing outside this crate uses it yet; the address uses `tax_reporting`.

Pinned source: [rust/crates/calculations/tax/src/group.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/group.rs). Git blob `5f95464e6c2f1e79100e8e1ca386f819752eed1a`.

**Observed at the pin.** consolidate_group_tax aggregates supplied incomes, floors total at zero, applies supplied rate and floors savings calculation.

**Implementation and preservation contract.** Retain legacy modeled offsets without certifying perimeter, eligible relief or payment.

**Acceptance and floor.** Positive income plus loss reduces modeled base; all loss gives zero; savings never negative.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/group.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/group.rs). Start at the pinned review anchor **struct SubsidiaryTax**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 5f95464e6c2f1e79100e8e1ca386f819752eed1a): GroupTaxRequest and GroupTaxResult are distinct.

Proposed qualified behavior: Pin approved entity scope, elimination inputs and FX; no authority or statutory consolidation choice from equal numerical values.

Revision 48 source observation at 2187ba166dcc (blob 5f95464e6c2f1e79100e8e1ca386f819752eed1a): Group calculator aggregates offsets from provided members.

Proposed protected behavior: Freeze group membership, approval and eligible tax basis; calculation cannot mutate constituent obligations.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/group.rs:8` (`pub struct SubsidiaryTax {`): Input contains entity ID and amount fields, and totals aggregate the subsidiary rows.

Reconciliation rule: Group result must track constituent entity identities and input revision rather than treating identical entity names as a reason to deduplicate.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/group.rs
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

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two distinct entity IDs with identical names remain separate rows; conflicting revisions of the same ID yield unresolved input rather than extra group membership.

Proposed acceptance IDs TFX07, TFX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0818 · rust/crates/calculations/tax/src/group.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/group.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/group.rs.md)

Source Git blob: 5f95464e6c2f1e79100e8e1ca386f819752eed1a. Companion SHA-256: 6ef4acb5a21db6e2ab3a0b24a3cccc218cd406fe1f712b4e405616e0a514207d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct SubsidiaryTax, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/group.rs#L8)
- [struct GroupTaxRequest, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/group.rs#L19)
- [fn default_group_rate, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/group.rs#L29)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
