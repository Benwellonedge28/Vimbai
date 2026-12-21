# Ownership

This file owns activation for Analytics.

Exact planned placement: [pinned master](../../../ANALYTICS-DESIGN.md) at source line 738; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting.

# Invariants

Planned module, absent at the pin. ANALYTICS-DESIGN.md line 738 specifies src/metrics/registry/activation.rs.

Required behavior: Activate authorized metric version once dependencies and representation qualify, retaining legacy historical editions.

Reconciliation rule: A metric registry's observed activation descriptor preserves original candidate version and supplied activation-result reference separately from actual report or computation.

# Integration

```text
authorised source dataset and versioned metric request
   ↓
activation for Analytics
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

Historical case `AR76-07` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1670; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A sample office count metric M1 edition 2 has a recorded activation request but no receipt; list M1 edition 2 and confirmation missing.

AR76-07 (NotRun): The chart and report include a forecast while one authoritative actual is missing. Expected: Mark forecast, actual, missing and stale separately; don't turn a forecast into actual or a missing row into zero.


---



### Revision 76: Activation For Analytics

**Planned; NotRun.** `src/metrics/registry/activation.rs` is absent from `2187ba166dcc`. See [ANALYTICS-DESIGN.md](../../../ANALYTICS-DESIGN.md), pinned blob `1744e8c92d8f0c86248716963080424a81ccaed3`, line 738.

Activate authorized metric version once dependencies and representation qualify, retaining legacy historical editions.

Acceptance: AR76-07 (NotRun): The chart and report include a forecast while one authoritative actual is missing. Expected: Mark forecast, actual, missing and stale separately; don't turn a forecast into actual or a missing row into zero.
