# Ownership

This file owns the monte carlo model contract for Valuation `financial_instruments/derivatives/options`. The planned target `src/financial_instruments/derivatives/options/monte_carlo_model.rs` appears in the [pinned master](../../../../VALUATION-DESIGN.md) at pinned source line 685.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For monte carlo model, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

Separate nonsecurity seeded simulation reproducibility from numerical approximation coverage. Only completed eligible draws can support the qualified estimate requested by the caller.

# Integration

```text
qualified business records and financial model assumptions
   ↓
monte carlo model
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible monte carlo model work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): With an agreed business scenario fixture of ten draws and matching seed/version, cancel after six and return six complete draw records with partial scope, not a completed valuation.

Shared acceptance context: Apply [V04](../../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
