<!-- Financial_Math inclusive fee contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the inclusive fee contract in Financial Math `fees`. Planned Rust target: `src/fees/inclusive_fee.rs`. See pinned Financial Math design at source line 764. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Recover fee and net from gross by approved formula and validate full conservation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Approved amounts and explicit fee terms
   ↓
Financial_Math inclusive fee contract
   ↓
Pure fee calculation
~~~

# Scalability

No semantic limit is imposed on valid fees records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by explicit owner rounding policy and stable per-line key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact compatible allocations; show residual and do not hide insufficient inputs.

# Errors

Use typed IneligibleWeight / IncompatibleUnit / Infeasible / ResidualUnallocated outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `fee_ref`, `qualified_base`, `rate`, `round_policy`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Allocation and rounding conservation (NotRun).** Distribute USD100.00 by explicit equal weights over IDs A, B and C at cent precision. With chosen largest remainder and stable A-first tie-break, outputs USD33.34, USD33.33 and USD33.33 sum to exactly USD100.00. Changing input order cannot change tie result. Keep no-coverage weights typed missing and no silent equal allocation for unsupported drivers. Verify the inclusive fee result tracks its own scoped evidence; an unavailable owner result stays unresolved.
