<!-- Budgeting accounting correction observation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the accounting correction observation contract for Budgeting `integration/accounting`. The planned target `src/integration/accounting/accounting_correction_observation.rs` appears in the pinned master at source line 2238.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Accounting actuals must be independently posted where required; a budget entry is never a journal. Keep accounting correction observation attached to the named integration / accounting record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
approved scope, policy and source results
   ↓
Budgeting accounting correction observation contract
   ↓
qualification of actual values and authoritative accounting basis
~~~

# Scalability

No semantic limit is imposed on eligible accounting correction observation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Separate synthetic fixture: Start a pinned accounting correction observation read, then revoke the synthetic Book grant before the next page. Subsequent output contains no protected values and is not labelled complete.
