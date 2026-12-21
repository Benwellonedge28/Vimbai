<!-- Src Integration Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src integration liabilities module surface and declared child composition, including `liability_budget_evidence.rs`, `obligation_reference.rs`. The pinned owner design declares `src/integration/liabilities/mod.rs` at line 2316.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. A reserve can support authorization without recognizing a payable or liability. Expose declared child interfaces: `liability_budget_evidence.rs`, `obligation_reference.rs`, `settlement_schedule_reference.rs`. Importing them does not authorize a mutation. Keep the previously verified interfaces `liability_budget_evidence.rs`, `obligation_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved scope, policy and source results
   ↓
Src Integration Liabilities composition boundary
   ↓
qualified obligation and fiscal exposure refs
~~~

# Scalability

No semantic limit is imposed on eligible integration / liabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Exercise the composition with the verified neighboring interfaces `liability_budget_evidence.rs`, `obligation_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
