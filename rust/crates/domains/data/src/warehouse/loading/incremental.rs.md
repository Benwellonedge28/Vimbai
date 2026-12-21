# Ownership

This file owns incremental for Data.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:407](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L407).

# Does not own

This file does not own financial recognition, report certification, transport delivery or accounting mutation.

# Invariants

Planned module, absent at the pin. DATA-DESIGN.md line 407 specifies src/warehouse/loading/incremental.rs.

Required behavior: Use scoped event identity and expected checkpoint for one logical delta update.

**File-specific invariant:** A replayed original batch is distinct from a new batch with equal rows.

# Integration

```text
authorised scoped dataset owner and declared schema
   ↓
incremental for Data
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

AR76-06 (NotRun): Duplicate committed event arrives, then an authorized correction changes one partition. Expected: Apply one logical delta and one linked correction; move only qualified checkpoint and never replay financial posting.


---



### Revision 76: Incremental For Data

**Planned; NotRun.** `src/warehouse/loading/incremental.rs` is absent from `2187ba166dcc`. See [DATA-DESIGN.md](../../../DATA-DESIGN.md), pinned blob `fb6ec8b69f7d8579dd06f881c144f0e981609658`, line 407.

Use scoped event identity and expected checkpoint for one logical delta update.

Acceptance: AR76-06 (NotRun): Duplicate committed event arrives, then an authorized correction changes one partition. Expected: Apply one logical delta and one linked correction; move only qualified checkpoint and never replay financial posting.

**File-specific proposed acceptance (NotRun):** Toy batch B2 retried retains original batch identity and no duplicate fact rows.

Original acceptance trace: `AR76-06`. This is design qualification only; execution and owner acceptance remain NotRun.
