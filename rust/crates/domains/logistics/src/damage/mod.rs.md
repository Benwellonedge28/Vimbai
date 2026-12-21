# Ownership

This file owns the damage module surface contract for Logistics `damage`. The planned target `src/damage/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1888.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Expose the mapped child interfaces: `affected_cargo.rs`, `condition_evidence.rs`, `custody_reference.rs`, `damage_record.rs`, `disposition_request.rs`, `financial_assessment_request.rs`, `inspection_reference.rs`, `quarantine_request.rs`, `reconciliation.rs`, `responsibility_evidence.rs`, `suspected_cause.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Do not infer spoilage, stock write-off or carrier liability from a condition observation alone.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
damage module surface
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible damage module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock report records one torn parcel and a second untouched. Condition row appears, no disposal or cost is derived.

Original acceptance context: Apply [Q](../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
