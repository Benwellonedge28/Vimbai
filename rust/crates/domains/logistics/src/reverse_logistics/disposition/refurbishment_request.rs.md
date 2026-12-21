<!-- Logistics refurbishment request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the refurbishment request contract for Logistics `reverse_logistics/disposition`. The planned target `src/reverse_logistics/disposition/refurbishment_request.rs` appears in the pinned master at source line 1641.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Attach refurbishment request to the exact named reverse logistics / disposition boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified discrepancy observations and current case decisions
   ↓
Logistics refurbishment request contract
   ↓
supervised exception and return review
~~~

# Scalability

No semantic limit is imposed on eligible refurbishment request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A missing carton signal opens a case only. An independently accepted return updates its own receipt while original shipment remains unchanged; neither case opening nor return proves refund. Verify the refurbishment request result tracks its own scoped evidence; an unavailable owner result stays unresolved.
