<!-- Logistics contract claim reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contract claim reference contract for Logistics `claims_coordination`. The planned target `src/claims_coordination/contract_claim_reference.rs` appears in the pinned master at source line 1935.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. For contract claim reference, bind original line, leg and owner evidence before authorizing a new reviewed state. Preserve unmatched scope and remaining quantities explicitly

# Integration

~~~text
qualified discrepancy observations and current case decisions
   ↓
Logistics contract claim reference contract
   ↓
supervised exception and return review
~~~

# Scalability

No semantic limit is imposed on eligible contract claim reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A missing carton signal opens a case only. An independently accepted return updates its own receipt while original shipment remains unchanged; neither case opening nor return proves refund. Check the contract claim reference boundary against the named owner proof.
