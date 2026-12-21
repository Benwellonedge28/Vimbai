<!-- Logistics forwarding instruction contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the forwarding instruction contract for Logistics `freight_forwarding`. The planned target `src/freight_forwarding/forwarding_instruction.rs` appears in the pinned master at source line 1311.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Attach forwarding instruction to the exact named freight forwarding boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
authorized civilian shipment metadata and independent owner determinations
   ↓
Logistics forwarding instruction contract
   ↓
governed compliance and handover review
~~~

# Scalability

No semantic limit is imposed on eligible forwarding instruction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A civilian shipment arrives with one required owner release missing. Keep eligibility unresolved and hold acceptance; no physical handling recommendation or inferred clearance is emitted. Verify the forwarding instruction result tracks its own scoped evidence; an unavailable owner result stays unresolved.
