# Ownership

This file owns generation execution for Reporting.

Exact repository placement verified against [pinned master](../../../REPORTING-DESIGN.md) line 951 for `rust/crates/domains/reporting/src/reports/generation/generation_execution.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 951 specifies src/reports/generation/generation_execution.rs.

Required behavior: Render against pinned snapshot; worker retries resume job without exposing unsealed partial artifact.

Reconciliation rule: Generation record distinguishes original requested cut, observed generation status, and independently supplied completed artifact reference.

# Integration

```text
authorised report request with verified owner evidence
   ↓
generation execution for Reporting
   ↓
authorised reviewer, recipient or publication consumer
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

File-specific proposed acceptance (NotRun): Fixture G1 interrupted with same first-page count as completed G2; view returns distinct coverage and no generated or newly published artifact.

Case trace: AR76-15 (preserved original local case).

AR76-15 (NotRun): Report generation exceeds memory/work budget, then resumes under a changed source cut. Expected: No partial artifact qualifies as generated. Resume only against the same durable identity/cut, or explicitly restart as new edition.


---



### Revision 76: Generation Execution For Reporting

**Planned; NotRun.** `src/reports/generation/generation_execution.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 951.

Render against pinned snapshot; worker retries resume job without exposing unsealed partial artifact.

Acceptance: AR76-15 (NotRun): Report generation exceeds memory/work budget, then resumes under a changed source cut. Expected: No partial artifact qualifies as generated. Resume only against the same durable identity/cut, or explicitly restart as new edition.
