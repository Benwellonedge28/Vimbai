<!-- Valuation non operating asset adjustment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the non operating asset adjustment contract for Valuation `business`. The planned target `src/business/non_operating_asset_adjustment.rs` appears in the pinned master at source line 751.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For non operating asset adjustment, bind the business record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
qualified business records and financial model assumptions
   ↓
Valuation non operating asset adjustment contract
   ↓
asset measurement review
~~~

# Scalability

No semantic limit is imposed on eligible non operating asset adjustment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A tagged stock classification and an asset quote refer to different units. Reject carryover and keep the existing measurement rather than converting without a qualified basis. Verify the non operating asset adjustment result tracks its own scoped evidence; an unavailable owner result stays unresolved.
