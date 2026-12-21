<!-- Budgeting period validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the period validation contract for Budgeting `validation`. The planned target `src/validation/period_validation.rs` appears in the pinned master at source line 2561.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Pin period validation with source edition, authorized scope and explicit time basis. Historical data does not reinterpret itself after an approval or policy change.

# Integration

~~~text
approved scope, policy and source results
   ↓
Budgeting period validation contract
   ↓
qualified control review and owner ports
~~~

# Scalability

No semantic limit is imposed on eligible period validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for period validation from another Book or owner revision. The current period validation evidence must not qualify, even with equal values; neither record is rewritten.
