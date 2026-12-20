<!-- Budgeting appropriation requirement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the appropriation requirement reference contract for Budgeting `integration/compliance`. The planned target `src/integration/compliance/appropriation_requirement_reference.rs` appears in the pinned master at source line 2366.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Compliance owns assessment; Budgeting applies explicitly approved controls only. Appropriation requirement reference carries exact source, scope, revision and responsible owner evidence. An observation cannot become a verified fact by presence alone.

# Integration

~~~text
approved scope, policy and source results
   ↓
Budgeting appropriation requirement reference contract
   ↓
qualified restriction/requirement references
~~~

# Scalability

No semantic limit is imposed on eligible appropriation requirement reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Separate synthetic fixture: Reuse the display label of appropriation requirement reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
