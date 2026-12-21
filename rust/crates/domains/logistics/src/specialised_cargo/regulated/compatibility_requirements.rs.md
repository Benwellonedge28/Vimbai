# Ownership

This file owns the compatibility requirements contract for Logistics `specialised_cargo/regulated`. The planned target `src/specialised_cargo/regulated/compatibility_requirements.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at source line 1688.

Exact owning design pin: [rust/crates/domains/logistics/LOGISTICS-DESIGN.md:1688](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/logistics/LOGISTICS-DESIGN.md#L1688).

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Capture compatibility requirements as an administrative record or qualified source reference only. No handling requirements, equipment operation, clearance decision or bypass procedure is derived.

**File-specific invariant:** An external administrative compatibility-review document reference remains opaque and edition-specific, without material combinations, calculations, storage or handling instructions.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
compatibility requirements
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible compatibility requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic ordinary consignment paperwork has external reference D@1 and no independent review at D@2. Reader returns D@2 unresolved and rejects compatibility contents.

Original acceptance trace: `rust/crates/domains/logistics/LOGISTICS-ACCEPTANCE-161.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
