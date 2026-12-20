<!-- Src Interest interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accrued_interest.rs`, `average_balance_interest.rs`, `capitalised_interest.rs`, `compound_interest.rs`, `continuous_interest.rs`, `daily_balance_interest.rs`, `declining_balance_interest.rs`, `interest_adjustment.rs`, `interest_context.rs`, `interest_on_arrears.rs`, `interest_result.rs`, `interest_validation.rs`, `simple_interest.rs`, `stepped_interest.rs`, `tiered_interest.rs`, `unpaid_interest.rs`, `variable_rate_interest.rs`. The pinned owner design declares `src/interest/mod.rs` at line 472.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `accrued_interest`, `average_balance_interest`, `capitalised_interest`, `compound_interest`, `continuous_interest`, `daily_balance_interest`, `declining_balance_interest`, `interest_adjustment`, `interest_context`, `interest_on_arrears`, `interest_result`, `interest_validation`, `simple_interest`, `stepped_interest`, `tiered_interest`, `unpaid_interest`, `variable_rate_interest`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `accrued_interest.rs`, `average_balance_interest.rs`, `capitalised_interest.rs`, `compound_interest.rs`, `continuous_interest.rs`, `daily_balance_interest.rs`, `declining_balance_interest.rs`, `interest_adjustment.rs`, `interest_context.rs`, `interest_on_arrears.rs`, `interest_result.rs`, `interest_validation.rs`, `simple_interest.rs`, `stepped_interest.rs`, `tiered_interest.rs`, `unpaid_interest.rs`, `variable_rate_interest.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved rates and balances
   ↓
Src Interest interface composition
   ↓
Interest mathematical results
~~~

# Scalability

No semantic limit is imposed on valid interest records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by contract/convention edition, time basis and rate segment. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound numerical working context and preserve qualified error estimates; no silent approximation.

# Errors

Use typed MissingRate / InvalidDomain / DenominatorZero / PrecisionLoss outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `principal_currency`, `rate_basis`, `interval`, `method`, `amount`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Zero-rate and discounted value (NotRun). A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. For this module, compare closure over `accrued_interest.rs`, `average_balance_interest.rs`, `capitalised_interest.rs`, `compound_interest.rs`, `continuous_interest.rs`, `daily_balance_interest.rs`, `declining_balance_interest.rs`, `interest_adjustment.rs`, `interest_context.rs`, `interest_on_arrears.rs`, `interest_result.rs`, `interest_validation.rs`, `simple_interest.rs`, `stepped_interest.rs`, `tiered_interest.rs`, `unpaid_interest.rs`, `variable_rate_interest.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
