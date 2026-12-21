# Ownership

This file owns forecast evidence for Analytics.

Exact planned placement: [pinned master](../../ANALYTICS-DESIGN.md) at source line 2866; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting.

# Invariants

Planned module, absent at the pin. ANALYTICS-DESIGN.md line 2866 specifies src/evidence/forecast_evidence.rs.

Required behavior: Preserve model assumptions and validation scope; qualified forecast is not actual.

Reconciliation rule: Forecast metadata binds the supplied model-result reference, input source cut and edition, separately from an observed actual outcome.

# Integration

```text
authorised source dataset and versioned metric request
   ↓
forecast evidence for Analytics
   ↓
authorised analytics or Reporting consumer
```

# Scalability

No semantic limit is imposed on qualified datasets, editions, query coverage or retained source revisions. Page by stable key and enforce explicit configurable budgets.

# Determinism

Freeze exact scope, versions, evidence cuts, ordering and numeric policy. Replays cannot change authorized identities or amounts.

# Resource safety

Use Safe Rust only. Page or stream bounded data, use checked accounting, release scratch on cancellation and retain verified checkpoints.

# Errors

Distinguish invalid, unauthorized, unsupported, stale, partial and unknown. Do not report an unexecuted effect or expose protected methods or data.

# Serialization

Version persisted or transferred records and bind canonical scope, cut, exact units/currencies and owner receipts. Minimize disclosure and never serialize credentials.

# Testing

Historical case `AR76-07` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1670; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A toy planning forecast F1 references cut C2 and result R3, with no observed actual result; read F1/R3 and actual absent.

AR76-07 (NotRun): The chart and report include a forecast while one authoritative actual is missing. Expected: Mark forecast, actual, missing and stale separately; don't turn a forecast into actual or a missing row into zero.


---



### Revision 76: Forecast Evidence For Analytics

**Planned; NotRun.** `src/evidence/forecast_evidence.rs` is absent from `2187ba166dcc`. See [ANALYTICS-DESIGN.md](../../ANALYTICS-DESIGN.md), pinned blob `1744e8c92d8f0c86248716963080424a81ccaed3`, line 2866.

Preserve model assumptions and validation scope; qualified forecast is not actual.

Acceptance: AR76-07 (NotRun): The chart and report include a forecast while one authoritative actual is missing. Expected: Mark forecast, actual, missing and stale separately; don't turn a forecast into actual or a missing row into zero.
