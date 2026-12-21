# Ownership

This file owns the foundation module surface contract in Investment `foundation`. Planned Rust target: `src/foundation/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 317. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `errors`, `identifiers`, `invariants`, `investment`, `investment_context`, `investment_quantity`, `investment_reference`, `investment_scope`, `investment_state`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Authorized instrument and portfolio facts
   ↓
foundation module surface
   ↓
Investment records
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible foundation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by scoped stable instrument, effective event order and operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use an expected revision at conditional admission; release locks before owner I/O.

# Errors

Use typed ScopeDenied / IncompatibleUnit / StaleEdition / EvidenceMissing outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `portfolio_ref`, `instrument_ref`, `scope`, `unit`, `edition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-A](../../INVESTMENT-ACCEPTANCE-139.md#d139-a) (NotRun). Change one stable scope or instrument despite equal ticker and assert no mutation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L317) declares this planned module, not an active implementation. Extend [D139-A](../../INVESTMENT-ACCEPTANCE-139.md#d139-a) using isolated synthetic fixtures only.

Same display ticker and class from two issuers and venues produce distinct stable identities. Booking by ticker alone returns ambiguity without mutating either record.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
