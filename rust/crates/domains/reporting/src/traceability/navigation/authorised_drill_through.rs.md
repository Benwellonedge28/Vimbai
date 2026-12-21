# Ownership

This file owns authorised drill through for Reporting.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:2210](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2210).

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance.

# Invariants

Planned module, absent at the pin. REPORTING-DESIGN.md line 2210 specifies src/traceability/navigation/authorised_drill_through.rs.

Required behavior: Require access per requested owner record even when aggregate shown; minimize unauthorized navigation details.

**File-specific invariant:** Drill-through trace record retains original aggregate edition and opaque supporting-record reference plus supplied review status, never opening protected record or deciding access.

# Integration

```text
authorised report request with verified owner evidence
   ↓
authorised drill through for Reporting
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



### Revision 76: Authorised Drill Through For Reporting

**Planned; NotRun.** `src/traceability/navigation/authorised_drill_through.rs` is absent from `2187ba166dcc`. See [REPORTING-DESIGN.md](../../../REPORTING-DESIGN.md), pinned blob `8f2ddade9300866c859edf346910ebaabbdc39e0`, line 2210.

Require access per requested owner record even when aggregate shown; minimize unauthorized navigation details.

Acceptance: AR76-12 (NotRun): A viewer can see totals but lacks permission to open line-level supporting records. Expected: Permit only allowed aggregates and authorized redacted drill-through. No leakage through source IDs, errors or artifacts.

**File-specific proposed acceptance (NotRun):** Two fake drill-through records share aggregate display title but differ supporting source pointers; reader lists admitted opaque metadata and no underlying record contents.

Original acceptance trace: `AR76-12`. This is design qualification only; execution and owner acceptance remain NotRun.
