<!-- Valuation extraction cash flow contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the extraction cash flow contract for Valuation `natural_resources`. The planned target `src/natural_resources/extraction_cash_flow.rs` appears in the pinned master at source line 858.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For extraction cash flow, keep proposed flows, verified cash, obligations and durable settlement distinct. Match original scope, currency, exact amount and source owner; this contract cannot execute a transfer.

# Integration

~~~text
qualified business records and financial model assumptions
   ↓
Valuation extraction cash flow contract
   ↓
asset measurement review
~~~

# Scalability

No semantic limit is imposed on eligible extraction cash flow work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A tagged stock classification and an asset quote refer to different units. Reject carryover and keep the existing measurement rather than converting without a qualified basis. Verify the extraction cash flow result tracks its own scoped evidence; an unavailable owner result stays unresolved.
