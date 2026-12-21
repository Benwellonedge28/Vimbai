# Ownership

This file owns supersession for Reporting.

Exact planned placement: [pinned master](../../../REPORTING-DESIGN.md) at source line 2390; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 2390 specifies src/revisions/publication/supersession.rs.

Required behavior: Append exact prior/new edition links, time and reasons; no in-place overwrite.

Reconciliation rule: Supersession metadata preserves predecessor and successor publication references and versions without rewriting the earlier artifact.

# Integration

```text
authorised report request with verified owner evidence
   ↓
supersession for Reporting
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

Historical case `AR76-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1674; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock publication P1 version 1 later has successor P2 version 2; read both and preserve original P1 reference.

AR76-11 (NotRun): An issued report gets a source correction after period close. Expected: Create linked restatement with reason, rebased evidence and independent approval. Original edition and receipts remain readable.


---



### Revision 76: Supersession For Reporting

**Planned; NotRun.** `src/revisions/publication/supersession.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 2390.

Append exact prior/new edition links, time and reasons; no in-place overwrite.

Acceptance: AR76-11 (NotRun): An issued report gets a source correction after period close. Expected: Create linked restatement with reason, rebased evidence and independent approval. Original edition and receipts remain readable.
