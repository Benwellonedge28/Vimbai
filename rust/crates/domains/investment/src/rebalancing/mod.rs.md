# Ownership

This file owns the rebalancing module surface contract in Investment `rebalancing`. Planned Rust target: `src/rebalancing/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 664. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `approval_reference`, `cash_flow_rebalancing`, `cost_impact`, `rebalancing_confirmation`, `rebalancing_policy`, `rebalancing_proposal`, `scheduled_rebalancing`, `tax_impact_reference`, `threshold_rebalancing`, `turnover_constraints`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Mandates, portfolio snapshots and owner decisions
   ↓
rebalancing module surface
   ↓
Investment proposal monitoring
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible rebalancing records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by model and approval editions followed by stable scenario ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate scenarios; do not permit output to route orders, modify holdings or silently relax constraints.

# Errors

Use typed Infeasible / AuthorityDenied / IncompatibleBasis / ProvisionalOnly outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `proposal_ref`, `scope`, `snapshot_rev`, `target_rev`, `evidence_state`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) (NotRun). Compare mandate-breach and unavailable states; assert every scenario remains non-executing. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L664) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) using only scoped synthetic fixtures:

A fully covered USD100 portfolio has USD35 concentrated. The hypothetical USD5 reduction is a proposal only; incompatible constraints give Infeasible without ordering, transferring or mutating the portfolio.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
