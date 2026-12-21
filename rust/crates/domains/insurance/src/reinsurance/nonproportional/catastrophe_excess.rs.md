# Ownership

This file owns the catastrophe excess contract for Insurance `reinsurance/nonproportional`. The planned target `src/reinsurance/nonproportional/catastrophe_excess.rs` appears in the [pinned master](../../../INSURANCE-DESIGN.md) at source line 795.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. For catastrophe excess, pin the reinsurance / nonproportional record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

The supplied treaty-layer reference and loss observations remain distinct from separately qualified recovery evidence.

# Integration

```text
participant scope and signed allocation terms
   ↓
catastrophe excess
   ↓
coverage and recoverables views
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible catastrophe excess work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ParticipationUnproven`, `TreatyNotEffective`, `AllocationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic gross claim USD60 links a layer reference and no recovery receipt; gross claim remains USD60, recovery status unavailable.

Apply [I05](../../../INSURANCE-ACCEPTANCE-164.md#i05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
