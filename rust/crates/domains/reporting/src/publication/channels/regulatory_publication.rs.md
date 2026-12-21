# Ownership

This file owns regulatory publication for Reporting.

Exact repository placement verified against [pinned master](../../../REPORTING-DESIGN.md) line 1992 for `rust/crates/domains/reporting/src/publication/channels/regulatory_publication.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 1992 specifies src/publication/channels/regulatory_publication.rs.

Required behavior: Use distinct external acceptance proof; internal publication isn't a regulatory filing.

Reconciliation rule: Regulatory publication record distinguishes internal generated/approved/published label from independently supplied filing acceptance reference.

# Integration

```text
authorised report request with verified owner evidence
   ↓
regulatory publication for Reporting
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

File-specific proposed acceptance (NotRun): Mock artifact F1 carries internal publication label but no external record, F2 links external acceptance pointer; view reports distinct status without filing or transmission.

Case trace: AR76-13 (preserved original local case).

AR76-13 (NotRun): An offline client renders based on earlier approved snapshot while independent approval happens elsewhere. Expected: Show historical/provisional status and cut. Never claim new publication or regulatory acceptance while offline.


---



### Revision 76: Regulatory Publication For Reporting

**Planned; NotRun.** `src/publication/channels/regulatory_publication.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 1992.

Use distinct external acceptance proof; internal publication isn't a regulatory filing.

Acceptance: AR76-13 (NotRun): An offline client renders based on earlier approved snapshot while independent approval happens elsewhere. Expected: Show historical/provisional status and cut. Never claim new publication or regulatory acceptance while offline.
