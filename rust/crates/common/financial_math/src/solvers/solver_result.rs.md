<!-- Financial_Math solver result contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the solver result contract in Financial Math `solvers`. Planned Rust target: `src/solvers/solver_result.rs`. See pinned Financial Math design at source line 815. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve candidate qualified residuals, numeric evidence and status rather than scalar default. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Qualified financial equations and allowed domains
   ↓
Financial_Math solver result contract
   ↓
Deterministic financial solver results
~~~

# Scalability

No semantic limit is imposed on valid solvers records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `equation_id`, `domain`, `tolerance`, `budget`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Root ambiguity, bounds and reproducibility (NotRun).** For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy. Verify the solver result result tracks its own scoped evidence; an unavailable owner result stays unresolved.
