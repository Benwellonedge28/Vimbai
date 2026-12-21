# Ownership

This file owns the specialised cargo / livestock module surface contract for Logistics `specialised_cargo/livestock`. The planned target `src/specialised_cargo/livestock/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at source line 1682.

Exact repository placement verified against pinned master line 1682; planned design only, not implementation evidence.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Expose the mapped child interfaces: `inspection_evidence.rs`, `welfare_requirements.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Reconciliation rule: Preserve welfare requirement document and inspection observation references as different opaque administrative record types; no physical handling or official qualification is derived. Exact direct child interfaces: welfare_requirements.rs, inspection_evidence.rs.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
specialised cargo / livestock module surface
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible specialised cargo / livestock module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic farm record attachments have identical labels but different source editions, one a welfare reference and one an inspection reference; keep both and create no handling or release action.

Apply [N](../../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
