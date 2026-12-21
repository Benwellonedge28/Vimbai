# Ownership

This file owns grain for Data.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:399](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L399).

# Does not own

This file does not own financial recognition, report certification, transport delivery or accounting mutation.

# Invariants

Planned module, absent at the pin. DATA-DESIGN.md line 399 specifies src/warehouse/facts/grain.rs.

Required behavior: Declare fact grain and stock versus flow semantics so aggregation never conflates daily balance with transactions.

**File-specific invariant:** Warehouse grain identifies the logical observation level independently of aggregation.

# Integration

```text
authorised scoped dataset owner and declared schema
   ↓
grain for Data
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

AR76-03 (NotRun): A cash balance appears on successive days alongside daily revenue flows. Expected: Use ending balance once and add compatible revenue flows; don't sum daily cash stock as though it were revenue.


---



### Revision 76: Grain For Data

**Planned; NotRun.** `src/warehouse/facts/grain.rs` is absent from `2187ba166dcc`. See [DATA-DESIGN.md](../../../DATA-DESIGN.md), pinned blob `fb6ec8b69f7d8579dd06f881c144f0e981609658`, line 399.

Declare fact grain and stock versus flow semantics so aggregation never conflates daily balance with transactions.

Acceptance: AR76-03 (NotRun): A cash balance appears on successive days alongside daily revenue flows. Expected: Use ending balance once and add compatible revenue flows; don't sum daily cash stock as though it were revenue.

**File-specific proposed acceptance (NotRun):** Toy rows for invoice I1 line 1 and line 2 stay separate at line grain.

Original acceptance trace: `AR76-03`. This is design qualification only; execution and owner acceptance remain NotRun.
