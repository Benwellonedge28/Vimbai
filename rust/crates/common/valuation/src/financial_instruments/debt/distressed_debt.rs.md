# Ownership

This file owns the distressed debt contract for Valuation `financial_instruments/debt`. The planned target `src/financial_instruments/debt/distressed_debt.rs` appears in the [pinned master](../../../VALUATION-DESIGN.md) at pinned source line 636.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For distressed debt, keep proposed flows, verified cash, obligations and durable settlement distinct. Match original scope, currency, exact amount and source owner; this contract cannot execute a transfer.

Qualify distressed-debt value only under stated timing, collateral/recovery scope and scenario. Missing recovery input is not default zero or par.

# Integration

```text
qualified business records and financial model assumptions
   ↓
distressed debt
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible distressed debt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare separately approved USD25 and USD40 recovery scenarios and preserve both. Omit recovery evidence and no definitive estimate or impairment recognition is exposed.

Shared acceptance context: Apply [V04](../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
