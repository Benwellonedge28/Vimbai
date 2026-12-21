<!-- Financial_Math calculation explanation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation explanation contract in Financial Math `results`. Planned Rust target: `src/results/calculation_explanation.rs`. See pinned Financial Math design at source line 868. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Publish qualified method, assumption and unit notes rather than advice. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Qualified pure calculation outcomes
   ↓
Financial_Math calculation explanation contract
   ↓
Caller-consumable result values
~~~

# Scalability

No semantic limit is imposed on valid results records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned original schema, method/version and stable case sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Isolate fixture and migration execution and preserve old wire format in compatibility only.

# Errors

Use typed UnsupportedSchema / PrecisionLoss / QualificationMissing / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `calculation_ref`, `value`, `unit`, `exactness`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Legacy compatibility and independently measured performance (NotRun).** Retain Treasury's existing monthly conventional basis and decimal/API behaviors. Qualified generalized schedules require stated frequency and source coverage rather than monthly default. Verify exact serialization and typed undefined versus zero, and compare deterministic concurrent and streamed results with isolated reference fixtures before measuring execution costs. An unrun scenario receives NotRun. Verify the calculation explanation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
