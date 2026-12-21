# Ownership

This file owns the losses module surface contract for Logistics `losses`. The planned target `src/losses/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1906.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Expose the mapped child interfaces: `confirmed_loss.rs`, `custody_discrepancy.rs`, `financial_assessment_request.rs`, `inventory_adjustment_request.rs`, `investigation_reference.rs`, `missing_cargo.rs`, `quantity_discrepancy.rs`, `reconciliation.rs`, `recovery_evidence.rs`, `shortage_record.rs`, `suspected_theft.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Differentiate missing measurement, suspected loss and accepted confirmed shortage.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
losses module surface
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible losses module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One incomplete count and one verified shortage each report one unit unavailable; only confirmed shortage qualifies to administrative reporting.

Original acceptance context: Apply [Q](../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
