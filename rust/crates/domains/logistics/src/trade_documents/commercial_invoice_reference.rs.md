<!-- Logistics commercial invoice reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the commercial invoice reference contract for Logistics `trade_documents`. The planned target `src/trade_documents/commercial_invoice_reference.rs` appears in the pinned master at source line 1810.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Keep commercial invoice reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence

# Integration

~~~text
authorized civilian shipment metadata and independent owner determinations
   ↓
Logistics commercial invoice reference contract
   ↓
governed compliance and handover review
~~~

# Scalability

No semantic limit is imposed on eligible commercial invoice reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A civilian shipment arrives with one required owner release missing. Keep eligibility unresolved and hold acceptance; no physical handling recommendation or inferred clearance is emitted. Check the commercial invoice reference boundary against the named owner proof.
