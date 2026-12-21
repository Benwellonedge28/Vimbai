# Ownership

This file owns the consistency module surface contract in Investment `consistency`. Planned Rust target: `src/consistency/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 1080. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `conflict_detection`, `idempotency_context`, `invariant_validation`, `operation_identity`, `quantity_reservation`, `version_preconditions`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Scoped Investment commands and owner outcomes
   ↓
consistency module surface
   ↓
Atomic application gates
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible consistency records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by durable cause sequence then scoped original operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues, preserve owner stages and release storage locks before owner lookup.

# Errors

Use typed AuthorityExpired / StaleRevision / OwnerUnavailable / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `operation_id`, `expected_revision`, `intent`, `decision`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) (NotRun). Inject lost reply and revoke authority, preserving historic snapshots and one applied effect. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L1080). This file documents a planned module, not current runtime behavior. Extend [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) with an isolated synthetic fixture:

Replay one exact recorded observation and return its original outcome. Evidence at stale policy revision 4 with current revision 5 remains an observation without authoritative mutation or posting.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
