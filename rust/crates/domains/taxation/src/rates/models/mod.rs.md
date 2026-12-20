<!-- Src Rates Models interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compound_rate.rs`, `fixed_amount_rate.rs`, `marginal_rate.rs`, `maximum_rate.rs`, `minimum_rate.rs`, `per_unit_rate.rs`, `progressive_rate.rs`, `proportional_rate.rs`, `regressive_rate.rs`, `tiered_rate.rs`. The pinned owner design declares `src/rates/models/mod.rs` at line 691.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Expose mapped local interfaces: `compound_rate.rs`, `fixed_amount_rate.rs`, `marginal_rate.rs`, `maximum_rate.rs`, `minimum_rate.rs`, `per_unit_rate.rs`, `progressive_rate.rs`, `proportional_rate.rs`, `regressive_rate.rs`, `tiered_rate.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `compound_rate.rs`, `fixed_amount_rate.rs`, `marginal_rate.rs`, `maximum_rate.rs`, `minimum_rate.rs`, `per_unit_rate.rs`, `progressive_rate.rs`, `proportional_rate.rs`, `regressive_rate.rs`, `tiered_rate.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
Src Rates Models interface composition
   ↓
exact tax determination and review
~~~

# Scalability

No semantic limit is imposed on eligible rates / models module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Synthetic tax base USD 100, approved fixture rate 0.10 yields USD 10 candidate; missing rate produces UnknownRate, not 0. An explicitly approved zero rate remains a separate outcome. For this module, compare closure over `compound_rate.rs`, `fixed_amount_rate.rs`, `marginal_rate.rs`, `maximum_rate.rs`, `minimum_rate.rs`, `per_unit_rate.rs`, `progressive_rate.rs`, `proportional_rate.rs`, `regressive_rate.rs`, `tiered_rate.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
