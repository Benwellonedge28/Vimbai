# Ownership

This file owns the mandates module surface contract in Investment `mandates`. Planned Rust target: `src/mandates/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 693. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `concentration_limits`, `currency_restrictions`, `geographic_restrictions`, `investment_limits`, `investment_mandate`, `leverage_limits`, `liquidity_requirements`, `mandate_breach`, `mandate_history`, `mandate_reference`, `mandate_validation`, `permitted_investments`, `prohibited_investments`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Investment mandate owner and qualified measurements
   ↓
mandates module surface
   ↓
Investment mandate policies
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible mandates records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by model and approval editions followed by stable scenario ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate scenarios; do not permit output to route orders, modify holdings or silently relax constraints.

# Errors

Use typed Infeasible / AuthorityDenied / IncompatibleBasis / ProvisionalOnly outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `mandate_ref`, `edition`, `effective_interval`, `measure`, `approved_scope`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) (NotRun). Compare mandate-breach and unavailable states; assert every scenario remains non-executing. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L693) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) using only scoped synthetic fixtures:

USD35 of USD100 breaches a current approved 30% mandate, but the same-valued position in another portfolio cannot inherit the threshold. Return scoped breach only, not an order.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
