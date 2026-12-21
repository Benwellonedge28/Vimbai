# Ownership

This file owns the commutation request contract for Pensions `actuarial_integration/valuations`. The planned target `src/actuarial_integration/valuations/commutation_request.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 1224.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For commutation request, pin the actuarial integration / valuations record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Reference the selected source benefit and requested commutation basis; a valuation request is not a settlement authorization.

# Integration

```text
qualified custodian statement and actuarial inputs
   ↓
commutation request
   ↓
funding and fiduciary review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible commutation request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A requested commutation estimate on USD100 remains pending when estimate USD95 arrives; settlement total is unchanged.

Apply [P04](../../../PENSIONS-ACCEPTANCE-164.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
