# Ownership

This file owns the continuous processing module surface contract in Investment `continuous_processing`. Planned Rust target: `src/continuous_processing/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 997. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `incremental_allocation`, `incremental_exposure`, `incremental_performance`, `incremental_portfolio_value`, `incremental_positions`, `market_observation_application`, `processing_watermark`, `projection_recovery`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Pinned observations and committed events
   ↓
continuous processing module surface
   ↓
Investment checkpointed projections
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible continuous processing records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by durable cause sequence then scoped original operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues, preserve owner stages and release storage locks before owner lookup.

# Errors

Use typed AuthorityExpired / StaleRevision / OwnerUnavailable / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `stream_ref`, `watermark`, `snapshot_rev`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) (NotRun). Inject lost reply and revoke authority, preserving historic snapshots and one applied effect. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L997) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) using only scoped synthetic fixtures:

Replay original committed observation after response loss and advance the derived checkpoint only once. Independently store stale-revision evidence as pending without changing the qualified checkpoint.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
