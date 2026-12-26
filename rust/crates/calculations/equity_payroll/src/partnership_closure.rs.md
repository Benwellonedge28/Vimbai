# Partner closure and revaluation model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to the partnerships domain, which had the same rules and keeps the records: winding up to
[dissolution.rs](../../../domains/partnerships/src/dissolution.rs.md) and revaluation to [revaluation.rs](../../../domains/partnerships/src/revaluation.rs.md).

Pinned source: [rust/crates/calculations/equity_payroll/src/partnership_closure.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/partnership_closure.rs). Git blob `0b026997ee2baaf055ed8c5087f6f45015670d58`.

**Observed at the pin.** dissolve_partnership models realization and settlements; revalue_partnership generates gain/loss suggestions under goodwill setting.

**Implementation and preservation contract.** Keep zero-loss and creditor fallback and goodwill branches, no dissolution or payment.

**Acceptance and floor.** Equal book value and proceeds, missing creditor cash input and distinct goodwill branches.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/partnership_closure.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_closure.rs). Start at the pinned review anchor **struct AssetRealization**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/partnership_closure.rs:8` (`pub struct AssetRealization {`): The module defines an asset realization input record separately from dissolution calculation outputs.

Revision 53 source observation at 2187ba166dcc (blob 0b026997ee2baaf055ed8c5087f6f45015670d58): Separate closure math produces computed results.

Proposed protected behavior: Preserve creditor and partner waterfall policy, unknown rather than assumed paid, and exact creditor coverage.

Revision 35 source observation at 2187ba166dcc (blob 0b026997ee2baaf055ed8c5087f6f45015670d58): The pinned calculator uses f64 and substitutes amount owed when creditor paid is missing.

Proposed protected behavior: Require exact qualified source receipts and amount categories. Do not treat expected proceeds, creditor claims and actually mapped payments as interchangeable. Conserve verified realized proceeds, eligible payments and declared remaining assets, with implied differences unresolved.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain asset reference, observed amount source and scenario edition separately; a calculated realization value cannot imply actual disposal or received money.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/partnership_closure.rs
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

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Protected representation: Record exact amount data, approved ordering basis, creditor evidence statuses and versioned closure scenario digest.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Use mock asset records A1 and A2 with equal proposed realization value but only A1 has source observation; preserve independent references and no actual transfer or disposal status.

Proposed acceptance IDs GCX08, GCX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PT04, PT05, PT08, PT09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0739 · rust/crates/calculations/equity_payroll/src/partnership_closure.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_closure.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_closure.rs.md)

Source Git blob: 0b026997ee2baaf055ed8c5087f6f45015670d58. Companion SHA-256: d4b0472b32e8aeea5a671fe2b4be5a9401685a44661672b3cc5643c7d7df26d7.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct AssetRealization, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_closure.rs#L8)
- [struct CreditorSettlement, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_closure.rs#L18)
- [struct PartnerSettlement, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_closure.rs#L27)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
