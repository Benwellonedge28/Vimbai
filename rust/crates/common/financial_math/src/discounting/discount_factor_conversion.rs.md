<!-- Financial_Math discount factor conversion contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the discount factor conversion contract in Financial Math `discounting`. Planned Rust target: `src/discounting/discount_factor_conversion.rs`. See pinned Financial Math design at source line 518. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Convert under explicit source/target conventions and date basis. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Approved financial rates and curve references
   ↓
Financial_Math discount factor conversion contract
   ↓
Financial discount factors
~~~

# Scalability

No semantic limit is imposed on valid discounting records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by contract/convention edition, time basis and rate segment. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound numerical working context and preserve qualified error estimates; no silent approximation.

# Errors

Use typed MissingRate / InvalidDomain / DenominatorZero / PrecisionLoss outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `input_ref`, `method_rev`, `period`, `factor`, `precision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Zero-rate and discounted value (NotRun).** A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result. Verify the discount factor conversion result tracks its own scoped evidence; an unavailable owner result stays unresolved.
