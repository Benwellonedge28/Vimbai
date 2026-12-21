# Ownership

This file owns the specialised cargo module surface contract for Logistics `specialised_cargo`. The planned target `src/specialised_cargo/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 1664.

Exact owning design pin: [rust/crates/domains/logistics/LOGISTICS-DESIGN.md:1664](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/logistics/LOGISTICS-DESIGN.md#L1664).

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Track only authorized administrative descriptors, qualified observations, and references to externally issued policy decisions. Do not prescribe handling conditions, cargo engineering, route evasion, weaponized use, biological handling, legal clearance or equipment control. Missing evidence cannot qualify release. Expose the mapped child interfaces: `bulk/`, `compatibility.rs`, `fragile/`, `high_value/`, `livestock/`, `oversized/`, `regulated/`, `requirements.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

**File-specific invariant:** Expose independently supplied ordinary civilian cargo administrative profile-document metadata only; no restricted material, actual cargo value, procedures or physical activity. Direct owner-local child contracts: `bulk/mod.rs.md`, `compatibility.rs.md`, `fragile/mod.rs.md`, `high_value/mod.rs.md`, `livestock/mod.rs.md`, `module-requirements.rs.md`, `oversized/mod.rs.md`, `regulated/mod.rs.md`, `validation.rs.md`.

# Integration

```text
authorized civilian shipment metadata and independent owner determinations
   ↓
specialised cargo module surface
   ↓
governed compliance and handover review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible specialised cargo module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationMissing`, `PermissionUnverified`, `BoundaryDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `ObservationRef`, `Scope`, `PermitRef`, `QualificationStatus`, `OwnerSource`, `EffectiveTime`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../LOGISTICS-ACCEPTANCE-161.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Reader receives two different profile document references, one reviewed and another pending. Keeps separate statuses and no routing, handling or clearance.

Original acceptance trace: `rust/crates/domains/logistics/LOGISTICS-ACCEPTANCE-161.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
