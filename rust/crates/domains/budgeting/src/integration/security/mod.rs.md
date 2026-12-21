# Ownership

This file owns the integration / security module surface contract for Budgeting `integration/security`. The planned target `src/integration/security/mod.rs` appears in the [pinned master](../../../BUDGETING-DESIGN.md) at source line 2402.

Exact planned placement: [pinned master](../../../BUDGETING-DESIGN.md) at source line 2402; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. No credential or role minting. Check effective permission on admission and commit. Expose declared child interfaces: `appropriation_authority.rs`, `budget_access.rs`, `budget_resource_descriptor.rs`, `budget_revision_authority.rs`, `delegated_authority_reference.rs`, `security_decision_reference.rs`, `security_evidence.rs`. Importing them does not authorize a mutation.

Reconciliation rule: The composition facade lists the seven independently documented reference and evidence descriptor interfaces only; preserve each supplied source-reference ID and edition independently from any downstream budget, appropriation or posting outcome. No credentials, permission decision or mutation is performed by this passive surface. Direct child contracts: `appropriation_authority.rs`, `budget_access.rs`, `budget_resource_descriptor.rs`, `budget_revision_authority.rs`, `delegated_authority_reference.rs`, `security_decision_reference.rs`, `security_evidence.rs`.

# Integration

```text
approved scope, policy and source results
   ↓
integration / security module surface
   ↓
current scope and authority evidence
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible integration / security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock review descriptor references security evidence E2 version 3 and budget resource R1, with a supplied decision record absent. Read exact reference IDs and missing outcome, and assert no budget change, external operation or personal data.

Apply [J](../../../BUDGETING-ACCEPTANCE-154.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
