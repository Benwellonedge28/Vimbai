# Ownership

This file owns the actuarial integration / assumptions module surface contract for Pensions `actuarial_integration/assumptions`. The planned target `src/actuarial_integration/assumptions/mod.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 1207.

Exact planned location: [pinned master](../../../PENSIONS-DESIGN.md) line 1207; design only, not implementation or execution evidence.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. Expose only mapped local interfaces: `disability_reference.rs`, `discount_rate_reference.rs`, `expense_reference.rs`, `inflation_reference.rs`, `longevity_reference.rs`, `mortality_reference.rs`, `retirement_reference.rs`, `salary_growth_reference.rs`, `withdrawal_reference.rs`. Importing the module does not advance a business state.

Reconciliation rule: The facade composes supplied assumptions with exact population cut and valuation-purpose references, keeping observed zero separate from absent or projected values. Exact direct child contracts: `disability_reference.rs`, `discount_rate_reference.rs`, `expense_reference.rs`, `inflation_reference.rs`, `longevity_reference.rs`, `mortality_reference.rs`, `retirement_reference.rs`, `salary_growth_reference.rs`, `withdrawal_reference.rs`.

# Integration

```text
qualified custodian statement and actuarial inputs
   ↓
actuarial integration / assumptions module surface
   ↓
funding and fiduciary review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial integration / assumptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture A1 contains supplied assumption zero, A2 missing and A3 projected estimate; retain three labels and no automatic actual observation.

Apply [P04](../../../PENSIONS-ACCEPTANCE-164.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
