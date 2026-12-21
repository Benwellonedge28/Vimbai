# Ownership

This file owns evidence completeness for Analytics.

Exact planned placement: [pinned master](../../ANALYTICS-DESIGN.md) at source line 2868; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting.

# Invariants

Planned module, absent at the pin. ANALYTICS-DESIGN.md line 2868 specifies src/evidence/evidence_completeness.rs.

Required behavior: Check inventory of required sources and unavailable gaps. Successful execution isn't proof of complete dataset.

Reconciliation rule: A completeness record retains exact expected and observed source descriptor IDs rather than substituting matching row counts for coverage.

# Integration

```text
authorised source dataset and versioned metric request
   ↓
evidence completeness for Analytics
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

Historical case `AR76-01` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1664; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy input expects A1 and A2, but receives A1 and A3. Output identifies missing A2 and extra A3 despite equal counts.

AR76-01 (NotRun): Query with no authorized matching rows, an unimplemented source, and a verified measured zero in three passes. Expected: Distinct Empty, NotRun/Unsupported and ObservedZero outcomes; no fabricated dataframe or amount.


---



### Revision 76: Evidence Completeness For Analytics

**Planned; NotRun.** `src/evidence/evidence_completeness.rs` is absent from `2187ba166dcc`. See [ANALYTICS-DESIGN.md](../../ANALYTICS-DESIGN.md), pinned blob `1744e8c92d8f0c86248716963080424a81ccaed3`, line 2868.

Check inventory of required sources and unavailable gaps. Successful execution isn't proof of complete dataset.

Acceptance: AR76-01 (NotRun): Query with no authorized matching rows, an unimplemented source, and a verified measured zero in three passes. Expected: Distinct Empty, NotRun/Unsupported and ObservedZero outcomes; no fabricated dataframe or amount.
