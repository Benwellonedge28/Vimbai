# Ownership

This file owns the settlement module surface contract in Investment `settlement`. Planned Rust target: `src/settlement/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 414. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Track both legs and partial/unknown outcomes independently, recovering by original operation rather than sending money or assets. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Independent cash and custody confirmations
   ↓
settlement module surface
   ↓
Investment settlement status
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible settlement records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `transaction_ref`, `operation_id`, `cash_ref`, `asset_ref`, `outcome`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L414) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using only scoped synthetic fixtures:

Confirm USD40 cash and six of ten units independently. Lost response lookup returns original settlement evidence once; four missing units remain unresolved and no cash or journal is issued.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
