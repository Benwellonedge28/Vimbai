# Ownership

This file owns the monitoring module surface contract in Investment `monitoring`. Planned Rust target: `src/monitoring/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 921. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `allocation_drift`, `concentration_breach`, `investment_monitor`, `mandate_breach`, `maturity_notification`, `missing_valuation`, `monitoring_event`, `performance_change`, `price_change`, `stale_data_detection`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Qualified valuations, reconciliation and mandates
   ↓
monitoring module surface
   ↓
Investment review notifications
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible monitoring records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by durable cause sequence then scoped original operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues, preserve owner stages and release storage locks before owner lookup.

# Errors

Use typed AuthorityExpired / StaleRevision / OwnerUnavailable / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `monitor_ref`, `snapshot_ref`, `policy_rev`, `kind`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) (related regression evidence; primary module case: [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d)) (NotRun). Inject lost reply and revoke authority, preserving historic snapshots and one applied effect. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L921) declares this planned module, not an active implementation. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) using isolated synthetic fixtures only.

An exact issuer exposure USD35 of fully covered USD100 against 30% proposes an alert only. Missing denominator is unresolved; neither sends an order nor changes mandates.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
