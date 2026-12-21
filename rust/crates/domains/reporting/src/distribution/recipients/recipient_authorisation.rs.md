# Ownership

This file owns recipient authorisation for Reporting.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:1914](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L1914).

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 1914 specifies src/distribution/recipients/recipient_authorisation.rs.

Required behavior: Recheck actual current report/edition and recipient rights at dispatch and retrieval.

**File-specific invariant:** Recipient-review reference record preserves opaque target audience descriptor and exact artifact edition with supplied review status separately from actual recipient delivery.

# Integration

```text
authorised report request with verified owner evidence
   ↓
recipient authorisation for Reporting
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

AR76-08 (NotRun): A cached report from prior authorisation or prior source cut exists after a Book access change. Expected: Refuse stale authorization and recheck current purpose/scope. Historical authorized rendering and current result stay separate.


---



### Revision 76: Recipient Authorisation For Reporting

**Planned; NotRun.** `src/distribution/recipients/recipient_authorisation.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 1914.

Recheck actual current report/edition and recipient rights at dispatch and retrieval.

Acceptance: AR76-08 (NotRun): A cached report from prior authorisation or prior source cut exists after a Book access change. Expected: Refuse stale authorization and recheck current purpose/scope. Historical authorized rendering and current result stay separate.

**File-specific proposed acceptance (NotRun):** Two mock recipient descriptors share label but differ artifact edition, only one links reviewed pointer; readout displays metadata only with no delivery.

Original acceptance trace: `AR76-08`. This is design qualification only; execution and owner acceptance remain NotRun.
