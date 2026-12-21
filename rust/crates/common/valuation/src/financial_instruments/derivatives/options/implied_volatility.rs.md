# Ownership

This file owns the implied volatility contract for Valuation `financial_instruments/derivatives/options`. The planned target `src/financial_instruments/derivatives/options/implied_volatility.rs` appears in the [pinned master](../../../../VALUATION-DESIGN.md) at pinned source line 689.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For implied volatility, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

Return a supported implied-volatility estimate only when quote, option assumptions and model range are compatible. Failure to find a solution is not zero volatility.

# Integration

```text
qualified business records and financial model assumptions
   ↓
implied volatility
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible implied volatility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic feasible quote revalues to reference price within supplied tolerance. A quote outside the registered attainable range yields a typed no-solution outcome and no volatility.

Shared acceptance context: Apply [V04](../../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
