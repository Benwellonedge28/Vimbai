# Ownership

This file owns the impairment indicator contract for Risk `financial_effects`. The planned target `src/financial_effects/impairment_indicator.rs` appears in the [pinned master](../../RISK-DESIGN.md) at pinned source line 992.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. For impairment indicator, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

An independently sourced impairment indicator can prompt accounting review but cannot determine recoverable amount, approve a write-down or post a journal.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
impairment indicator
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible impairment indicator work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Flag synthetic asset-value estimate decline USD100→USD90. Produce one scoped review flag, not a USD10 posted write-down. Substitute another asset's identical decline and require distinct source scope.

Original acceptance context: Apply [R02](../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
