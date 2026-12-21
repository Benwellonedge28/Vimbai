# Ownership

This file owns the fraud indicator reference contract for Procurement `security`. The planned target `src/security/fraud_indicator_reference.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 2534.

Exact repository placement verified against [pinned master](../../PROCUREMENT-DESIGN.md) line 2534 for `rust/crates/domains/procurement/src/security/fraud_indicator_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Keep fraud indicator reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence.

Reconciliation rule: External procurement discrepancy review indicators remain attributed administrative references, without inferring guilt or executing action.

# Integration

```text
governed procurement policy and current scoped actor
   ↓
fraud indicator reference
   ↓
review and minimum-necessary disclosure
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible fraud indicator reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two stationery invoice references share a label and an owner reports an indicator I. Reader preserves I pending and no allegation, payment or invoice reversal.

Case trace: [f](../../PROCUREMENT-ACCEPTANCE-161.md#f).

Apply [F](../../PROCUREMENT-ACCEPTANCE-161.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
