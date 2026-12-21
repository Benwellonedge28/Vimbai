# Ownership

This file owns the market update processing contract in Investment `benches`. Planned Rust target: `benches/market_update_processing.rs`. See pinned [Investment design](../INVESTMENT-DESIGN.md) at source line 1179. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Measure duplicate, delayed and stale marks; project exactly once where qualified. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Version-pinned synthetic investment workloads
   ↓
market update processing
   ↓
Correctness and measured scaling evidence
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible benches records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by recorded scope, source revision and stable mapping or query key. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep isolated migration output, bounded pages, owner receipt checks and reproducible fixtures.

# Errors

Use typed MappingMismatch / CursorInvalid / EvidenceMissing / NotRun outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `fixture_ref`, `pin`, `dataset_rev`, `scale`, `metric`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-H](../INVESTMENT-ACCEPTANCE-139.md#d139-h) (NotRun). Preserve totals while substituting wrong stable issue or source; block qualified activation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L1179) declares this planned module, not an active implementation. Extend [D139-H](../INVESTMENT-ACCEPTANCE-139.md#d139-h) using isolated synthetic fixtures only.

Replay an original scoped observation and then a successor edition. Original historical cut is unchanged, successor reflects once, and no portfolio effect occurs.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
