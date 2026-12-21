# Ownership

This file owns the measurement module surface contract in Investment `measurement`. Planned Rust target: `src/measurement/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 557. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose qualified owner valuation/measurement outputs and preserve recognized vs observed vs estimated states. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Accounting and Calculation owners
   ↓
measurement module surface
   ↓
Investment valuation projections
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible measurement records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `measurement_ref`, `basis`, `amount_currency`, `as_of`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L557) declares this planned module, not an active implementation. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using isolated synthetic fixtures only.

Record six independently delivered units separately from ten executed and USD2 assessed fee. Evidence for one rate cannot account for the outstanding four.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
