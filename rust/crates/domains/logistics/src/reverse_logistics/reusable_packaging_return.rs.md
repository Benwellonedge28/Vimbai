<!-- Logistics reusable packaging return contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reusable packaging return contract for Logistics `reverse_logistics`. The planned target `src/reverse_logistics/reusable_packaging_return.rs` appears in the pinned master at source line 1644.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. For reusable packaging return, bind original line, leg and owner evidence before authorizing a new reviewed state. Preserve unmatched scope and remaining quantities explicitly.

# Integration

~~~text
qualified discrepancy observations and current case decisions
   ↓
Logistics reusable packaging return contract
   ↓
supervised exception and return review
~~~

# Scalability

No semantic limit is imposed on eligible reusable packaging return work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A missing carton signal opens a case only. An independently accepted return updates its own receipt while original shipment remains unchanged; neither case opening nor return proves refund. Verify the reusable packaging return result tracks its own scoped evidence; an unavailable owner result stays unresolved.
