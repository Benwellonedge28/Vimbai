# Ownership

This file owns staging for Data.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:406](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L406).

# Does not own

This file does not own financial recognition, report certification, transport delivery or accounting mutation.

# Invariants

Planned module, absent at the pin. DATA-DESIGN.md line 406 specifies src/warehouse/loading/staging.rs.

Required behavior: Write bounded isolated staged segments, never presenting partial load as active.

**File-specific invariant:** Staging rows do not displace the prior approved edition.

# Integration

```text
authorised scoped dataset owner and declared schema
   ↓
staging for Data
   ↓
authorised analytical query or storage consumer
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

AR76-15 (NotRun): Report generation exceeds memory/work budget, then resumes under a changed source cut. Expected: No partial artifact qualifies as generated. Resume only against the same durable identity/cut, or explicitly restart as new edition.


---



### Revision 76: Staging For Data

**Planned; NotRun.** `src/warehouse/loading/staging.rs` is absent from `2187ba166dcc`. See [DATA-DESIGN.md](../../../DATA-DESIGN.md), pinned blob `fb6ec8b69f7d8579dd06f881c144f0e981609658`, line 406.

Write bounded isolated staged segments, never presenting partial load as active.

Acceptance: AR76-15 (NotRun): Report generation exceeds memory/work budget, then resumes under a changed source cut. Expected: No partial artifact qualifies as generated. Resume only against the same durable identity/cut, or explicitly restart as new edition.

**File-specific proposed acceptance (NotRun):** Toy row R4 in staging with invalid scope preserves previously approved R3.

Original acceptance trace: `AR76-15`. This is design qualification only; execution and owner acceptance remain NotRun.
