# Ownership

This file owns the option greeks contract contract for Valuation `sensitivity`. The planned target `src/sensitivity/option_greeks_contract.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 993.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. For option greeks contract, bind the sensitivity record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Keep financial model edition, exposure units and perturbation convention explicit. Sensitivities never imply live position changes or guaranteed outcomes.

# Integration

```text
approved valuation request and isolated model providers
   ↓
option greeks contract
   ↓
reviewable valuation evidence and Accounting intake
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible option greeks contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Under a synthetic valuation change of USD2 for a declared 1-unit spot bump, report USD2 per declared spot unit. A same numeric perturbation in percent without explicit conversion fails.

Shared acceptance context: Apply [V03](../../VALUATION-ACCEPTANCE-166.md#v03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
