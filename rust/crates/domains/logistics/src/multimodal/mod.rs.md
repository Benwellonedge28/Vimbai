# Ownership

This file owns the multimodal module surface contract for Logistics `multimodal`. The planned target `src/multimodal/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1374.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Expose the mapped child interfaces: `alternative_itinerary.rs`, `aviation/`, `connection.rs`, `connection_failure.rs`, `intermodal/`, `itinerary.rs`, `leg.rs`, `maritime/`, `mode_reference.rs`, `mode_selection.rs`, `rail/`, `reconciliation.rs`, `road/`, `waterways/`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Preserve administrative evidence independently across modes and report gaps explicitly.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
multimodal module surface
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible multimodal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Road leg confirmed, rail leg has acknowledgment only. Render separate outcomes and incomplete overall without reclassifying rail.

Original acceptance context: Apply [N](../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
