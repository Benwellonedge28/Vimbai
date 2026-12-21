# Ownership

This file owns the planned Trade context module composition over its exact direct child contracts. Owner master: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L410). The family scope is Book, organisation, jurisdiction-profile and effective-time observation context. Only the listed companion interfaces participate; no runtime module activation or implementation is claimed.

# Does not own

This file does not redefine child interfaces, owner-domain records or shared exact types. Qualified context requires exact scope, source edition and declared effective basis. It does not route actual transactions, issue regulatory decisions, grant permissions or perform owner financial actions.

# Invariants

Expose the named child contract set without duplicate alternate roots: book.rs, organisation.rs, jurisdiction.rs, commercial.rs, transaction.rs, authority.rs, effective_time.rs, execution.rs. Each child keeps exact source type, revision and owner references. Parent qualification requires every independently required child result; a valid-shaped aggregate cannot replace missing child evidence.

# Integration

```text
versioned context source references
   ↓
Trade context module composition
   ↓
scoped child results and qualified aggregate evidence
```

Direct child contract references:

- [`rust/crates/domains/trade/src/context/book.rs.md`](book.rs.md)
- [`rust/crates/domains/trade/src/context/organisation.rs.md`](organisation.rs.md)
- [`rust/crates/domains/trade/src/context/jurisdiction.rs.md`](jurisdiction.rs.md)
- [`rust/crates/domains/trade/src/context/commercial.rs.md`](commercial.rs.md)
- [`rust/crates/domains/trade/src/context/transaction.rs.md`](transaction.rs.md)
- [`rust/crates/domains/trade/src/context/authority.rs.md`](authority.rs.md)
- [`rust/crates/domains/trade/src/context/effective_time.rs.md`](effective_time.rs.md)
- [`rust/crates/domains/trade/src/context/execution.rs.md`](execution.rs.md)

# Scalability

No semantic limit is imposed on eligible context observations or child result collections. Bound operational work through configured budgets and retain explicit incomplete aggregate status rather than silently discard a child result.

# Determinism

Preserve the master-declared child identities and exact source scope, profile and revision. Same fixture and qualification evidence produces the same aggregate observation regardless of irrelevant result arrival order; semantic sequence is preserved.

# Resource safety

Implement later in safe Rust. Scope temporary fixture records and budget processing; cancellation releases unfinished work while preserving already qualified results. No live transactions or external operations are part of composition review.

# Errors

Return distinct outcomes for unavailable child, profile mismatch, incompatible record shape, incomplete evidence or exhausted resources. Missing required child evidence remains unresolved, not a successful empty child or substituted owner outcome.

# Serialization

Version context composition profile, exact child identity and revision, result kind and owner evidence references. Keep typed amount, currency, unit and explicit presence independently; absent, invalid, explicit null and exact zero remain distinct when applicable.

# Testing

**Proposed; NotRun.** Family fixture: Book A and Book B both contain local trade T-17; owner-supplied profile J-1. The explicit direct child set has 8 named references. Compare full set with variant missing `execution.rs`; partial aggregate remains incomplete even if other results match. Require qualified owner outcome and matching revision for each applicable child; only documentary coverage is established here.
