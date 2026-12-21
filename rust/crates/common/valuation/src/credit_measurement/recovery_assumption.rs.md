# Ownership

This file owns the recovery assumption contract for Valuation `credit_measurement`. The planned target `src/credit_measurement/recovery_assumption.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 923.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. For recovery assumption, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

Record approved recovery rate, effective horizon, currency and scenario with explicit missing/zero distinction. A recovery assumption is not externally confirmed collection.

# Integration

```text
approved method edition and verified or labelled market inputs
   ↓
recovery assumption
   ↓
pure calculation owner and reviewed results
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible recovery assumption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): In a synthetic scenario, an approved recovery rate 0 gives known projected recovery 0; remove approval and require missing assumption rather than valid zero or a settlement event.

Shared acceptance context: Apply [V02](../../VALUATION-ACCEPTANCE-166.md#v02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
