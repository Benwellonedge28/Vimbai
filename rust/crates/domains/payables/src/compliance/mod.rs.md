# Ownership

This file owns the compliance module surface contract for Payables `compliance`. The planned target `src/compliance/mod.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at source line 2449.

Exact planned location: [pinned master](../../PAYABLES-DESIGN.md) line 2449; design only, not implementation or execution evidence.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Expose declared child interfaces: `compliance_evidence.rs`, `cross_border_requirement_binding.rs`, `expenditure_authority_binding.rs`, `invoice_requirement_binding.rs`, `procurement_compliance_binding.rs`, `public_sector_requirement_binding.rs`, `record_retention_binding.rs`, `restricted_fund_binding.rs`, `sanctions_screening_binding.rs`, `supplier_eligibility_binding.rs`, `tax_requirement_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: The compliance evidence projection preserves review edition and pending status; an item label alone cannot establish a qualified result. Exact direct child contracts: `compliance_evidence.rs`, `cross_border_requirement_binding.rs`, `expenditure_authority_binding.rs`, `invoice_requirement_binding.rs`, `procurement_compliance_binding.rs`, `public_sector_requirement_binding.rs`, `record_retention_binding.rs`, `restricted_fund_binding.rs`, `sanctions_screening_binding.rs`, `supplier_eligibility_binding.rs`, `tax_requirement_binding.rs`.

# Integration

```text
current scoped policy editions and qualified owner evidence
   ↓
compliance module surface
   ↓
approved decision and secure disclosure
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record review C1 pending and C2 passed for another item, retain two explicit statuses and no settlement effect.

Apply [H](../../PAYABLES-ACCEPTANCE-159.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
