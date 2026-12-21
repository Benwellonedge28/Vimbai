<!-- Financial_Math calculation provenance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation provenance contract in Financial Math `provenance`. Planned Rust target: `src/provenance/calculation_provenance.rs`. See pinned Financial Math design at source line 894. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Capture approved method/backend and supplied facts; no underlying proof assumption. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Exact requester facts and mathematical witness
   ↓
Financial_Math calculation provenance contract
   ↓
Calculation reproducibility
~~~

# Scalability

No semantic limit is imposed on valid provenance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `request_ref`, `input_ref`, `method_rev`, `policy_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Root ambiguity, bounds and reproducibility (NotRun).** For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy. Verify the calculation provenance result tracks its own scoped evidence; an unavailable owner result stays unresolved.
