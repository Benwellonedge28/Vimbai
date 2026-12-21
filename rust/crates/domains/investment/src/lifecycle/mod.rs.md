# Ownership

This file owns the lifecycle module surface contract in Investment `lifecycle`. Planned Rust target: `src/lifecycle/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 945. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `acquisition`, `active_investment`, `appraisal`, `approval`, `closure`, `commitment`, `disposal`, `impairment_indicator`, `monitoring`, `opportunity`, `realization`, `state_machine`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Approved record commands and independent receipts
   ↓
lifecycle module surface
   ↓
Investment state machine
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible lifecycle records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by scoped stable instrument, effective event order and operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use an expected revision at conditional admission; release locks before owner I/O.

# Errors

Use typed ScopeDenied / IncompatibleUnit / StaleEdition / EvidenceMissing outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `investment_id`, `operation_id`, `state`, `effective_at`, `owner_receipt`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-A](../../INVESTMENT-ACCEPTANCE-139.md#d139-a) (related regression evidence; primary module case: [D139-E](../../INVESTMENT-ACCEPTANCE-139.md#d139-e)) (NotRun). Change one stable scope or instrument despite equal ticker and assert no mutation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L945) declares this planned module, not an active implementation. Extend [D139-E](../../INVESTMENT-ACCEPTANCE-139.md#d139-e) using isolated synthetic fixtures only.

USD1,000 approved, USD600 committed, USD400 deployed describe separate lifecycle states. Neither partial deployment nor approval establishes completed benefits.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
