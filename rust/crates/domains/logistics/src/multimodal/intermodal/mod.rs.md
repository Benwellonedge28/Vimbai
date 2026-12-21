# Ownership

This file owns the multimodal / intermodal module surface contract for Logistics `multimodal/intermodal`. The planned target `src/multimodal/intermodal/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 1400.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Expose the mapped child interfaces: `connection_validation.rs`, `container_transfer.rs`, `mode_transfer.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Bind mode-change observations to the exact preceding and succeeding leg; transfer evidence is not final receipt.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
multimodal / intermodal module surface
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible multimodal / intermodal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One fixture has road-to-rail handoff but no rail delivery. Mark only the linked leg transfer, not end delivery.

Original acceptance context: Apply [N](../../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
