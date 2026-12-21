<!-- Budgeting investment income projection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the investment income projection contract for Budgeting `integration/investment`. The planned target `src/integration/investment/investment_income_projection.rs` appears in the pinned master at source line 2304.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. No purchase, trade or settlement from a planned allocation. Label investment income projection as planned or derived; freeze inputs and approved method. Do not substitute estimated value for qualified actual or fabricate uncertainty.

# Integration

~~~text
approved scope, policy and source results
   ↓
Budgeting investment income projection contract
   ↓
qualified investment appraisal and risk references
~~~

# Scalability

No semantic limit is imposed on eligible investment income projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Separate synthetic fixture: For investment income projection, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
