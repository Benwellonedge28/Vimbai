# Ownership

This file owns the execution records module surface contract in Investment `execution_records`. Planned Rust target: `src/execution_records/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 403. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `broker_reference`, `execution_allocation`, `execution_cost`, `execution_reconciliation`, `execution_reference`, `order_reference`, `partial_execution`, `trade_confirmation`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Verified execution observations
   ↓
execution records module surface
   ↓
Investment execution records
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible execution records records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `trade_ref`, `fee_ref`, `amount_currency`, `execution_at`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L403). This file documents a planned module, not current runtime behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) with an isolated synthetic fixture:

Replay one observed fill for ten at USD4 after lost reply. One execution record has USD40 gross and a distinct USD2 fee; recording submits no order.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
