# Ownership

This file owns private publication for Reporting.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:1989](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L1989).

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 1989 specifies src/publication/channels/private_publication.rs.

Required behavior: Restrict eligible audience at current lookup; having artifact URI is insufficient.

**File-specific invariant:** Private publication record preserves opaque audience and artifact-edition pointers separate from publish/received status; no private content access or publication through read facade.

# Integration

```text
authorised report request with verified owner evidence
   ↓
private publication for Reporting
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

AR76-12 (NotRun): A viewer can see totals but lacks permission to open line-level supporting records. Expected: Permit only allowed aggregates and authorized redacted drill-through. No leakage through source IDs, errors or artifacts.


---



### Revision 76: Private Publication For Reporting

**Planned; NotRun.** `src/publication/channels/private_publication.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 1989.

Restrict eligible audience at current lookup; having artifact URI is insufficient.

Acceptance: AR76-12 (NotRun): A viewer can see totals but lacks permission to open line-level supporting records. Expected: Permit only allowed aggregates and authorized redacted drill-through. No leakage through source IDs, errors or artifacts.

**File-specific proposed acceptance (NotRun):** Two synthetic private publication descriptors share report title but different audience and edition IDs; one has missing publication receipt pointer. Reader lists metadata without publishing.

Original acceptance trace: `AR76-12`. This is design qualification only; execution and owner acceptance remain NotRun.
