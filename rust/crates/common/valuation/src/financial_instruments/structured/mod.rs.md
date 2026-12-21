# Ownership

This file owns the financial instruments / structured module surface contract for Valuation `financial_instruments/structured`. The planned target `src/financial_instruments/structured/mod.rs` appears in the [pinned master](../../../VALUATION-DESIGN.md) at source line 708.

Exact planned placement: [pinned master](../../../VALUATION-DESIGN.md) at source line 708; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. Expose only the mapped local interfaces: `asset_backed_security.rs`, `embedded_derivative.rs`, `mortgage_backed_security.rs`, `structured_note.rs`, `tranche_valuation.rs`. Importing the module makes no provider call and records no financial effect.

Reconciliation rule: Structured instrument measurement metadata preserves exact source component references and independent valuation evidence. Direct child contracts: `asset_backed_security.rs`, `embedded_derivative.rs`, `mortgage_backed_security.rs`, `structured_note.rs`, `tranche_valuation.rs`.

# Integration

```text
qualified business records and financial model assumptions
   ↓
financial instruments / structured module surface
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible financial instruments / structured module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic description identifies components A,B with only A valuation observed; show incomplete evidence rather than qualified combined value.

Apply [V04](../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
