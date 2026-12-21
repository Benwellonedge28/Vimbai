# Ownership

This file owns the employment injury benefit contract for Insurance `social_insurance`. The planned target `src/social_insurance/employment_injury_benefit.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 769.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. For employment injury benefit, pin the social insurance record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Keep the externally supplied benefit determination and receipt reference separate, with no individual injury assessment or entitlement inference.

# Integration

```text
participant scope and signed allocation terms
   ↓
employment injury benefit
   ↓
coverage and recoverables views
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible employment injury benefit work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ParticipationUnproven`, `TreatyNotEffective`, `AllocationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture benefit B1 has an outcome record but no confirmed payment; both states remain separately visible with no payment initiation.

Apply [I05](../../INSURANCE-ACCEPTANCE-164.md#i05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
