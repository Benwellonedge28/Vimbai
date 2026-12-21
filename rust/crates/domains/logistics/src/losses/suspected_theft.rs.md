# Ownership

This file owns the suspected theft contract for Logistics `losses`. The planned target `src/losses/suspected_theft.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 1909.

Exact repository placement verified against [pinned master](../../LOGISTICS-DESIGN.md) line 1909 for `rust/crates/domains/logistics/src/losses/suspected_theft.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Attach suspected theft to the exact named losses boundary, keeping claimed, accepted and independently verified status separate.

Reconciliation rule: An ordinary stock discrepancy observation is distinct from a verified independent investigation outcome; no culpability or financial claim derives from discrepancy metadata.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
suspected theft
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible suspected theft work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A paper parcel count report differs from a receipt; no reviewed investigation outcome supplied. Expect discrepancy pending, no named offender or loss claim inferred.

Case trace: [q](../../LOGISTICS-ACCEPTANCE-161.md#q).

Apply [Q](../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
