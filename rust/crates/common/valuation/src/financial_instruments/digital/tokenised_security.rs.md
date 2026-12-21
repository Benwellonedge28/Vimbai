# Ownership

This file owns the tokenised security contract for Valuation `financial_instruments/digital`. The planned target `src/financial_instruments/digital/tokenised_security.rs` appears in the [pinned master](../../../VALUATION-DESIGN.md) at source line 727.

Exact planned placement: [pinned master](../../../VALUATION-DESIGN.md) at source line 727; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For tokenised security, enforce data-use scope and current authorization at the destination. An eligible source or locally cached record does not imply redistribution rights.

Reconciliation rule: Tokenised instrument measurement metadata retains underlying legal reference and displayed representation identity as separate source fields without executing any transaction.

# Integration

```text
qualified business records and financial model assumptions
   ↓
tokenised security
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible tokenised security work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy reference descriptor names underlying U and display representation R, while observed value missing; preserve both refs and value unknown.

Apply [V04](../../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
