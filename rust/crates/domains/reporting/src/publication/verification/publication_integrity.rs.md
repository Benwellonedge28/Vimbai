# Ownership

This file owns publication integrity for Reporting.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:2008](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2008).

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 2008 specifies src/publication/verification/publication_integrity.rs.

Required behavior: Verify published bytes and scope against exact signed-off edition.

**File-specific invariant:** Publication integrity descriptor retains supplied external verification result and exact source artifact edition reference, not cryptographic operation or proof inferred from display status.

# Integration

```text
authorised report request with verified owner evidence
   ↓
publication integrity for Reporting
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

AR76-09 (NotRun): A generated report is reviewed, changes before approval, and publication is attempted. Expected: Old review/approval cannot authorize changed content. Keep generated, approved, published and independent assurance separate.


---



### Revision 76: Publication Integrity For Reporting

**Planned; NotRun.** `src/publication/verification/publication_integrity.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 2008.

Verify published bytes and scope against exact signed-off edition.

Acceptance: AR76-09 (NotRun): A generated report is reviewed, changes before approval, and publication is attempted. Expected: Old review/approval cannot authorize changed content. Keep generated, approved, published and independent assurance separate.

**File-specific proposed acceptance (NotRun):** Two hypothetical artifact records share title, one has supplied review pointer linked to different edition; reader reports unmatched and no verification or publication.

Original acceptance trace: `AR76-09`. This is design qualification only; execution and owner acceptance remain NotRun.
