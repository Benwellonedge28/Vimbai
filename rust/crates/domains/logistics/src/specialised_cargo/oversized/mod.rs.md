# Ownership

This file owns the specialised cargo / oversized module surface contract for Logistics `specialised_cargo/oversized`. The planned target `src/specialised_cargo/oversized/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at source line 1672.

Exact repository placement verified against pinned master line 1672; planned design only, not implementation evidence.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Expose the mapped child interfaces: `dimensional_constraints.rs`, `equipment_requirements.rs`, `permit_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Reconciliation rule: Keep dimensional-constraint descriptor, equipment-requirement reference and permit-document reference as independent historical records, not geometry or operating instructions. Exact direct child interfaces: dimensional_constraints.rs, equipment_requirements.rs, permit_reference.rs.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
specialised cargo / oversized module surface
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible specialised cargo / oversized module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional furniture consignment has a dimensional descriptor ID and equipment-reference ID but no permit-document reference; the reader retains the missing association without authorizing or dispatching cargo.

Apply [N](../../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
