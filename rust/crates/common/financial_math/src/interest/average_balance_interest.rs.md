<!-- Financial_Math average balance interest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the average balance interest contract in Financial Math `interest`. Planned Rust target: `src/interest/average_balance_interest.rs`. See pinned Financial Math design at source line 475. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require weighted time basis and compatible balance series, not arithmetic mean by default. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Approved rates and balances
   ↓
Financial_Math average balance interest contract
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

**Proposed; NotRun.** **Zero-rate and discounted value (NotRun).** A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. Verify the average balance interest result tracks its own scoped evidence; an unavailable owner result stays unresolved.
