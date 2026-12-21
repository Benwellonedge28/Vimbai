# Ownership

This file owns the planned Trade markets module composition over its exact direct child contracts. Owner master: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L603). The family scope is market profile reference, observation and revision. Only the listed companion interfaces participate; no runtime module activation or implementation is claimed.

# Does not own

This file does not redefine child interfaces, owner-domain records or shared exact types. Market record observation and qualified source applicability remain separate. It does not route actual transactions, issue regulatory decisions, grant permissions or perform owner financial actions.

# Invariants

Expose the named child contract set without duplicate alternate roots: registry.rs, domestic.rs, regional.rs, international.rs, market_access.rs, market_conditions.rs, market_data_references.rs, eligibility.rs. Each child keeps exact source type, revision and owner references. Parent qualification requires every independently required child result; a valid-shaped aggregate cannot replace missing child evidence.

# Integration

```text
versioned markets source references
   ↓
Trade markets module composition
   ↓
scoped child results and qualified aggregate evidence
```

Direct child contract references:

- [`rust/crates/domains/trade/src/markets/registry.rs.md`](registry.rs.md)
- [`rust/crates/domains/trade/src/markets/domestic.rs.md`](domestic.rs.md)
- [`rust/crates/domains/trade/src/markets/regional.rs.md`](regional.rs.md)
- [`rust/crates/domains/trade/src/markets/international.rs.md`](international.rs.md)
- [`rust/crates/domains/trade/src/markets/market_access.rs.md`](market_access.rs.md)
- [`rust/crates/domains/trade/src/markets/market_conditions.rs.md`](market_conditions.rs.md)
- [`rust/crates/domains/trade/src/markets/market_data_references.rs.md`](market_data_references.rs.md)
- [`rust/crates/domains/trade/src/markets/eligibility.rs.md`](eligibility.rs.md)

# Scalability

No semantic limit is imposed on eligible markets observations or child result collections. Bound operational work through configured budgets and retain explicit incomplete aggregate status rather than silently discard a child result.

# Determinism

Preserve the master-declared child identities and exact source scope, profile and revision. Same fixture and qualification evidence produces the same aggregate observation regardless of irrelevant result arrival order; semantic sequence is preserved.

# Resource safety

Implement later in safe Rust. Scope temporary fixture records and budget processing; cancellation releases unfinished work while preserving already qualified results. No live transactions or external operations are part of composition review.

# Errors

Return distinct outcomes for unavailable child, profile mismatch, incompatible record shape, incomplete evidence or exhausted resources. Missing required child evidence remains unresolved, not a successful empty child or substituted owner outcome.

# Serialization

Version markets composition profile, exact child identity and revision, result kind and owner evidence references. Keep typed amount, currency, unit and explicit presence independently; absent, invalid, explicit null and exact zero remain distinct when applicable.

# Testing

**Proposed; NotRun.** Family fixture: Market M1 and M2 share display label but different scoped source IDs. The explicit direct child set has 8 named references. Compare full set with variant missing `eligibility.rs`; partial aggregate remains incomplete even if other results match. Require qualified owner outcome and matching revision for each applicable child; only documentary coverage is established here.
