# Ownership

This file owns the derivatives module surface contract in Investment `derivatives`. Planned Rust target: `src/derivatives/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 499. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `collateral_reference`, `derivative_reference`, `derivative_settlement`, `exercise_event`, `expiry_event`, `forward_position`, `futures_position`, `margin_reference`, `notional_exposure`, `option_position`, `premium_reference`, `swap_position`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Approved instruments and custodian observations
   ↓
derivatives module surface
   ↓
Investment exposure and settlement views
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible derivatives records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `instrument_ref`, `contract_leg`, `notional`, `valuation_ref`, `settlement_state`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L499) declares this planned module, not an active implementation. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using isolated synthetic fixtures only.

Confirmed USD40 cash with missing unit settlement stays partial. Keep declared exercised quantity basis separate with no issuance or posting.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
