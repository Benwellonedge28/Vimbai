<!-- Src Pricing Currency module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named currency module interfaces, including `rate_evidence.rs`, `rounding.rs`. The pinned owner design declares `src/pricing/currency/mod.rs` at line 1096.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. Expose the mapped local interfaces: `conversion.rs`, `exchange_rate.rs`, `rate_evidence.rs`, `rounding.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `rate_evidence.rs`, `rounding.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved offer edition and selected billing scope
   ↓
Src Pricing Currency module boundary
   ↓
checkout preview and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible pricing / currency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quoted USD5 plan changes to USD6 before further purchases. Existing accepted USD5 remains documented; new checkout requires an updated confirmed offer. In a synthetic composition fixture, import each previously qualified child (`rate_evidence.rs`, `rounding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
