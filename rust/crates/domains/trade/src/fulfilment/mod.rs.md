# Ownership

This file owns the planned Trade fulfilment module composition over its exact direct child contracts. Owner master: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L1072). The family scope is fulfilment plan, dispatch, receipt and acceptance observation scopes. Only the listed companion interfaces participate; no runtime module activation or implementation is claimed.

# Does not own

This file does not redefine child interfaces, owner-domain records or shared exact types. All four numbers separate, no implicit completion. It does not route actual transactions, issue regulatory decisions, grant permissions or perform owner financial actions.

# Invariants

Expose the named child contract set without duplicate alternate roots: aggregate.rs, plan.rs, milestones.rs, partial_fulfilment.rs, multiple_shipments.rs, multiple_deliveries.rs, outstanding_obligations.rs, over_delivery.rs, under_delivery.rs, exceptions.rs, completion.rs. Each child keeps exact source type, revision and owner references. Parent qualification requires every independently required child result; a valid-shaped aggregate cannot replace missing child evidence.

# Integration

```text
versioned fulfilment source references
   ↓
Trade fulfilment module composition
   ↓
scoped child results and qualified aggregate evidence
```

Direct child contract references:

- [`rust/crates/domains/trade/src/fulfilment/aggregate.rs.md`](aggregate.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/plan.rs.md`](plan.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/milestones.rs.md`](milestones.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/partial_fulfilment.rs.md`](partial_fulfilment.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/multiple_shipments.rs.md`](multiple_shipments.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/multiple_deliveries.rs.md`](multiple_deliveries.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/outstanding_obligations.rs.md`](outstanding_obligations.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/over_delivery.rs.md`](over_delivery.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/under_delivery.rs.md`](under_delivery.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/exceptions.rs.md`](exceptions.rs.md)
- [`rust/crates/domains/trade/src/fulfilment/completion.rs.md`](completion.rs.md)

# Scalability

No semantic limit is imposed on eligible fulfilment observations or child result collections. Bound operational work through configured budgets and retain explicit incomplete aggregate status rather than silently discard a child result.

# Determinism

Preserve the master-declared child identities and exact source scope, profile and revision. Same fixture and qualification evidence produces the same aggregate observation regardless of irrelevant result arrival order; semantic sequence is preserved.

# Resource safety

Implement later in safe Rust. Scope temporary fixture records and budget processing; cancellation releases unfinished work while preserving already qualified results. No live transactions or external operations are part of composition review.

# Errors

Return distinct outcomes for unavailable child, profile mismatch, incompatible record shape, incomplete evidence or exhausted resources. Missing required child evidence remains unresolved, not a successful empty child or substituted owner outcome.

# Serialization

Version fulfilment composition profile, exact child identity and revision, result kind and owner evidence references. Keep typed amount, currency, unit and explicit presence independently; absent, invalid, explicit null and exact zero remain distinct when applicable.

# Testing

**Proposed; NotRun.** Family fixture: order 10 units, shipped 9, delivered 8, accepted 7. The explicit direct child set has 11 named references. Compare full set with variant missing `completion.rs`; partial aggregate remains incomplete even if other results match. Require qualified owner outcome and matching revision for each applicable child; only documentary coverage is established here.
