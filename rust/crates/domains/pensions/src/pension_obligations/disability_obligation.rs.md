# Ownership

This file owns the disability obligation contract for Pensions `pension_obligations`. The planned target `src/pension_obligations/disability_obligation.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 1158.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For disability obligation, pin the pension obligations record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Use only the supplied qualified obligation estimate and its valuation basis without making eligibility determinations.

# Integration

```text
qualified custodian statement and actuarial inputs
   ↓
disability obligation
   ↓
funding and fiduciary review
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible disability obligation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD80 estimated obligation and a separate USD10 observed benefit are displayed separately; neither replaces the other.

Apply [P04](../../PENSIONS-ACCEPTANCE-164.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
