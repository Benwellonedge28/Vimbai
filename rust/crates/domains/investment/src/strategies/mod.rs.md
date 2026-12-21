# Ownership

This file owns the strategies module surface contract in Investment `strategies`. Planned Rust target: `src/strategies/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 677. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `active_strategy`, `capital_preservation`, `custom_strategy`, `growth_strategy`, `income_strategy`, `liability_driven_strategy`, `passive_strategy`, `strategy_definition`, `strategy_evaluation`, `strategy_objective`, `strategy_version`, `sustainable_strategy`, `value_strategy`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Approved strategy policy and historical evidence
   ↓
strategies module surface
   ↓
Investment comparison and oversight
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible strategies records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by model and approval editions followed by stable scenario ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate scenarios; do not permit output to route orders, modify holdings or silently relax constraints.

# Errors

Use typed Infeasible / AuthorityDenied / IncompatibleBasis / ProvisionalOnly outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `strategy_ref`, `edition`, `objective`, `basis`, `decision_scope`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) (NotRun). Compare mandate-breach and unavailable states; assert every scenario remains non-executing. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L677) declares this planned module, not an active implementation. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) using isolated synthetic fixtures only.

Infeasible hypothetical strategy preserves assigned holdings with no execution output. A feasible scenario still remains a proposal only.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
