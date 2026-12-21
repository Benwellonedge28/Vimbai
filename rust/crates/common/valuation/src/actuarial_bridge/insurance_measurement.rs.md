# Ownership

This file owns the insurance measurement contract for Valuation `actuarial_bridge`. The planned target `src/actuarial_bridge/insurance_measurement.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 901.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. For insurance measurement, bind the actuarial bridge record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Bind an approved insurer aggregate financial scenario to currency, date and scope. A modeled coverage amount is not a claim approval or cash payment.

# Integration

```text
approved method edition and verified or labelled market inputs
   ↓
insurance measurement
   ↓
pure calculation owner and reviewed results
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible insurance measurement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Receive approved scoped USD20 financial projection and present it as modeled only. A USD20 figure from another portfolio is rejected despite equal value.

Shared acceptance context: Apply [V02](../../VALUATION-ACCEPTANCE-166.md#v02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
