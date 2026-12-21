# Ownership

This file owns the numerical backend contract in Financial Math `solvers`. Planned Rust target: `src/solvers/numerical_backend.rs`. See pinned [Financial Math design](../../FINANCIAL-MATH-DESIGN.md) at pinned source line 828. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only.

# Invariants

Use established numeric library with deterministic rounding/capability only for financial use. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

Bind the approved numeric backend and numeric capabilities to each request. Treat budget exhaustion separately from unsupported requested precision; do not silently fall back to binary floating point. A candidate must meet the requested bound in the original financial equation.

# Integration

```text
Qualified financial equations and allowed domains
   ↓
numerical backend
   ↓
Deterministic financial solver results
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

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

File-specific proposed acceptance (NotRun): Evaluate the synthetic equation 3x = USD1 under an explicitly allowed precision with bounded residual and retain the backend and achieved precision. Refuse the same input if the chosen backend cannot honor the required precision, rather than returning a rounded candidate as exact.

Shared acceptance context: See [D143-F](../../FINANCIAL-MATH-ACCEPTANCE-143.md#d143-f) (NotRun). Verify candidate(s) against original financial cashflow equations and check reproducible qualified failure. Include one explicit violation of the file-level invariant and compare scoped outcomes.
