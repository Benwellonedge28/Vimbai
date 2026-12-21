# Ownership

This file owns the performance module surface contract in Investment `performance`. Planned Rust target: `src/performance/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 571. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose return/attribution/history ports without numerical duplication; no sample output accepted as factual. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Qualified valuations, transaction flows and benchmarks
   ↓
performance module surface
   ↓
Investment performance read model
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible performance records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, measure revision then compatible instrument or segment ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded authorized observation pages, and keep inaccessible or stale data out of qualified outputs.

# Errors

Use typed Incomparable / DenominatorUndefined / EvidenceMissing / CoverageIncomplete outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `snapshot_ref`, `period`, `flow_basis`, `method`, `result_ref`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-C](../../INVESTMENT-ACCEPTANCE-139.md#d139-c) (NotRun). Remove one value or change basis while matching display totals; qualify only comparable covered results. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L571) declares this planned module, not an active implementation. Extend [D139-C](../../INVESTMENT-ACCEPTANCE-139.md#d139-c) using isolated synthetic fixtures only.

Qualified same-basis 100→110 with no flows yields 10%. Missing closing evidence is unavailable and legacy 8% remains an unqualified sample.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
