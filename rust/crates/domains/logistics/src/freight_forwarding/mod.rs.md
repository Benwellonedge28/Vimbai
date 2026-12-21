# Ownership

This file owns the freight forwarding module surface contract for Logistics `freight_forwarding`. The planned target `src/freight_forwarding/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1310.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Expose the mapped child interfaces: `agent_reference.rs`, `booking_reference.rs`, `carrier_coordination.rs`, `consolidation_reference.rs`, `delivery_coordination.rs`, `documentation_status.rs`, `forwarding_instruction.rs`, `forwarding_order.rs`, `principal_reference.rs`, `reconciliation.rs`, `service_completion.rs`, `transfer_coordination.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Forwarder handoff records administrative arrival and required owner release independently.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
freight forwarding module surface
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible freight forwarding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Use boxed stationery received by forwarder with one missing release record. Report forwarded paperwork and arrival observation, but not acceptance or cleared movement; no instructions emitted.

Original acceptance context: Apply [N](../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
