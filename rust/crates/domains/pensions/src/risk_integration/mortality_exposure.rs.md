# Ownership

This file owns the mortality exposure contract for Pensions `risk_integration`. The planned target `src/risk_integration/mortality_exposure.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1424.

Exact repository placement verified against pinned master line 1424; planned design only, not implementation evidence.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For mortality exposure, pin the risk integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Reconciliation rule: Record external mortality exposure provenance and observation period separately from expected funding return.

# Integration

```text
qualified custodian statement and actuarial inputs
   ↓
mortality exposure
   ↓
funding and fiduciary review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible mortality exposure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An exposure record cites scenario revision S2 and a funding observation cites S1; keep exposures separate and do not replace verified zero return with expected 25.

Apply [P04](../../PENSIONS-ACCEPTANCE-164.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
