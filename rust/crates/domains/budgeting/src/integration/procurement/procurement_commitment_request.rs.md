<!-- Budgeting procurement commitment request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the procurement commitment request contract for Budgeting `integration/procurement`. The planned target `src/integration/procurement/procurement_commitment_request.rs` appears in the pinned master at source line 2272.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Procurement owns award and accepted goods; Budgeting owns reserve conversion. Bind procurement commitment request to qualified status, exact available capacity, period and original scope. No approval or reservation status proves recognition, transfer or posting.

# Integration

~~~text
approved scope, policy and source results
   ↓
Budgeting procurement commitment request contract
   ↓
qualified purchase obligations and releases
~~~

# Scalability

No semantic limit is imposed on eligible procurement commitment request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped procurement commitment request evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
