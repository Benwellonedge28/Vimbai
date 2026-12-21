# Ownership

This file owns publication request for Reporting.

Exact planned placement: [pinned master](../../REPORTING-DESIGN.md) at source line 1983; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 1983 specifies src/publication/publication_request.rs.

Required behavior: Bind exact report version, approved artifact/expected digest, audience and applicable authority.

Reconciliation rule: The request descriptor retains original request identity, requested artifact edition and recorded target metadata separately from observed publication.

# Integration

```text
authorised report request with verified owner evidence
   ↓
publication request for Reporting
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

Historical case `AR76-09` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1672; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A synthetic stationery report request R1 refers to artifact A2 and no publication receipt; read R1/A2 and publication absent.

AR76-09 (NotRun): A generated report is reviewed, changes before approval, and publication is attempted. Expected: Old review/approval cannot authorize changed content. Keep generated, approved, published and independent assurance separate.


---



### Revision 76: Publication Request For Reporting

**Planned; NotRun.** `src/publication/publication_request.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 1983.

Bind exact report version, approved artifact/expected digest, audience and applicable authority.

Acceptance: AR76-09 (NotRun): A generated report is reviewed, changes before approval, and publication is attempted. Expected: Old review/approval cannot authorize changed content. Keep generated, approved, published and independent assurance separate.
