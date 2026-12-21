# Ownership

This file owns the collective investments module surface contract in Investment `collective_investments`. Planned Rust target: `src/collective_investments/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 461. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `exchange_traded_fund`, `fund_distribution`, `fund_lookthrough`, `fund_redemption`, `fund_reference`, `fund_subscription`, `mutual_fund_position`, `underlying_exposure`, `unit_trust_position`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Fund and custody authorized records
   ↓
collective investments module surface
   ↓
Investment fund positions
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible collective investments records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `fund_ref`, `class_ref`, `units`, `nav_basis`, `as_of`, `receipt`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L461) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using only scoped synthetic fixtures:

Ten externally executed fund units and six custody-confirmed units leave four unresolved despite cash evidence. No provider submission by the facade.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
