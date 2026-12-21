# Ownership

This file owns the capital projects module surface contract in Investment `capital_projects`. Planned Rust target: `src/capital_projects/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 514. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `benefits_realization`, `capital_deployment`, `initial_outlay`, `installation_cost_reference`, `project_cash_flows`, `project_commitment`, `project_completion`, `project_exit`, `project_investment`, `project_monitoring`, `project_register`, `residual_value_reference`, `working_capital_reference`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Projects, Costing and Accounting evidence
   ↓
capital projects module surface
   ↓
Investment project views
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible capital projects records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by forecast vintage, reporting cutoff and scoped source ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage appraisal and reviewer work without submitting purchase or funding instructions.

# Errors

Use typed BasisUnavailable / EvidenceMissing / UnsupportedScenario / OutdatedReview outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `project_ref`, `basis`, `period`, `amount_currency`, `source_rev`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-E](../../INVESTMENT-ACCEPTANCE-139.md#d139-e) (NotRun). Compare frozen forecasts, approved budget and independent deployment; no implicit action. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L514). This file documents a planned module, not current runtime behavior. Extend [D139-E](../../INVESTMENT-ACCEPTANCE-139.md#d139-e) with an isolated synthetic fixture:

A scoped project's USD1,000 authorized, USD600 committed, and USD400 evidenced deployment remain independent facts. None permits payout or implies completion.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
