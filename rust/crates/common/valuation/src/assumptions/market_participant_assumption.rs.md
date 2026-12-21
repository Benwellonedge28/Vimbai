# Ownership

This file owns the market participant assumption contract for Valuation `assumptions`. The planned target `src/assumptions/market_participant_assumption.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 497.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. For market participant assumption, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

A market-participant estimate binds its approved market, asset scope and as-of revision; internal forecasts are not silently relabeled as externally observed inputs.

# Integration

```text
approved method edition and verified or labelled market inputs
   ↓
market participant assumption
   ↓
pure calculation owner and reviewed results
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible market participant assumption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given approved quantity 8 in market M1 and separately an internal forecast 9, select only the qualified M1 assumption. Missing qualified evidence for M2 remains unresolved, not 8 or 9.

Shared acceptance context: Apply [V02](../../VALUATION-ACCEPTANCE-166.md#v02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
