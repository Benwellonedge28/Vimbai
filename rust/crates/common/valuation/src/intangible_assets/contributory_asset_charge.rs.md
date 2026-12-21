<!-- Valuation contributory asset charge contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contributory asset charge contract for Valuation `intangible_assets`. The planned target `src/intangible_assets/contributory_asset_charge.rs` appears in the pinned master at source line 820.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. For contributory asset charge, bind the intangible assets record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
qualified business records and financial model assumptions
   ↓
Valuation contributory asset charge contract
   ↓
asset measurement review
~~~

# Scalability

No semantic limit is imposed on eligible contributory asset charge work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A tagged stock classification and an asset quote refer to different units. Reject carryover and keep the existing measurement rather than converting without a qualified basis. Verify the contributory asset charge result tracks its own scoped evidence; an unavailable owner result stays unresolved.
