# Ownership

This file owns the custody module surface contract in Investment `custody`. Planned Rust target: `src/custody/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 816. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `custodian_reference`, `custody_account_reference`, `custody_position_comparison`, `custody_reconciliation`, `custody_statement`, `external_holding_reference`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
External custodian evidence authority
   ↓
custody module surface
   ↓
Investment custody references
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible custody records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `account_ref`, `custodian_ref`, `instrument_ref`, `quantity`, `as_of`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L816). This file documents a planned module, not current runtime behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) with an isolated synthetic fixture:

Distinguish ten executed, six custody-confirmed and four unresolved even with a USD40 cash acknowledgement. Do not create delivery or posting for the remaining four.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
