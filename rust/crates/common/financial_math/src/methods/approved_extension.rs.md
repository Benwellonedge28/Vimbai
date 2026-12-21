# Ownership

This file owns the approved extension contract in Financial Math `methods`. Planned Rust target: `src/methods/approved_extension.rs`. See pinned [Financial Math design](../../FINANCIAL-MATH-DESIGN.md) at pinned source line 889. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only.

# Invariants

Accept registered pure financial methods only with scope and verification. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

Resolve the explicitly selected extension ID and revision against its approved financial scope and capability declaration before evaluation. Re-run the declared equation or residual check under the same precision; never promote an unverified candidate to a financial result.

# Integration

```text
Approved method definitions and compatibility
   ↓
approved extension
   ↓
Financial method registry
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid methods records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `method_id`, `edition`, `capability`, `definition`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Use approved extension R4 to propose USD100 for the synthetic equation x + USD20 = USD120; require exact zero residual and retain R4 in result provenance. Offer USD105 under the same revision and reject the nonzero residual. The same USD100 from stale R3 cannot satisfy R4 selection.

Shared acceptance context: See [D143-F](../../FINANCIAL-MATH-ACCEPTANCE-143.md#d143-f) (NotRun). Verify candidate(s) against original financial cashflow equations and check reproducible qualified failure. Include one explicit violation of the file-level invariant and compare scoped outcomes.
