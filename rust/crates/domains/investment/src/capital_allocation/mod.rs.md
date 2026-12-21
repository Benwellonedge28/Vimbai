# Ownership

This file owns the capital allocation module surface contract in Investment `capital_allocation`. Planned Rust target: `src/capital_allocation/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 725. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `allocation_decision`, `available_capital`, `capital_budget_reference`, `capital_commitment`, `capital_rationing_problem`, `competing_projects`, `deployment_monitoring`, `investment_prioritization`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Capital budgets and qualified proposals
   ↓
capital allocation module surface
   ↓
Investment allocation review
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible capital allocation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by forecast vintage, reporting cutoff and scoped source ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage appraisal and reviewer work without submitting purchase or funding instructions.

# Errors

Use typed BasisUnavailable / EvidenceMissing / UnsupportedScenario / OutdatedReview outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `budget_ref`, `project_ref`, `period`, `amount_currency`, `decision`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-E](../../INVESTMENT-ACCEPTANCE-139.md#d139-e) (NotRun). Compare frozen forecasts, approved budget and independent deployment; no implicit action. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L725) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-E](../../INVESTMENT-ACCEPTANCE-139.md#d139-e) using only scoped synthetic fixtures:

Separate USD1,000 budget, USD600 commitments and USD400 evidenced deployment. Do not treat the USD600 unspent as uncommitted or create a reservation.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
