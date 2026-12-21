# Ownership

This file owns the lots module surface contract in Investment `lots`. Planned Rust target: `src/lots/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 371. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose approved lot qualification and matching without replacing Accounting cost recognition; preserve residual lots after partial close. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Canonical transactions and matching policy
   ↓
lots module surface
   ↓
Investment lot view
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible lots records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by scoped stable instrument, effective event order and operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use an expected revision at conditional admission; release locks before owner I/O.

# Errors

Use typed ScopeDenied / IncompatibleUnit / StaleEdition / EvidenceMissing outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `lot_ref`, `execution_ref`, `open_quantity`, `cost_basis`, `edition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

Retain [D139-A](../../INVESTMENT-ACCEPTANCE-139.md#d139-a) for related regression evidence. The primary module fixture is [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Change one stable scope or instrument despite equal ticker and assert no mutation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L371) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using only scoped synthetic fixtures:

Of ten executed, only six custody-confirmed units enter the evidenced lot view. Four remain unresolved even with cash evidence; no synthesized lot.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
