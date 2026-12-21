# Ownership

This file owns the planned Trade agency module composition over its exact direct child contracts. Owner master: [`rust/crates/domains/trade/TRADE-DESIGN.md`](../../TRADE-DESIGN.md#L705). The family scope is inert agency arrangement descriptors and owner-supplied commission observations. Only the listed companion interfaces participate; no runtime module activation or implementation is claimed.

# Does not own

This file does not redefine child interfaces, owner-domain records or shared exact types. Relationship and authority-reference label never grant power. It does not route actual transactions, issue regulatory decisions, grant permissions or perform owner financial actions.

# Invariants

Expose the named child contract set without duplicate alternate roots: principal.rs, agent.rs, authority.rs, commission_references.rs, obligations.rs. Each child keeps exact source type, revision and owner references. Parent qualification requires every independently required child result; a valid-shaped aggregate cannot replace missing child evidence.

# Integration

```text
versioned agency source references
   ↓
Trade agency module composition
   ↓
scoped child results and qualified aggregate evidence
```

Direct child contract references:

- [`rust/crates/domains/trade/src/agency/principal.rs.md`](principal.rs.md)
- [`rust/crates/domains/trade/src/agency/agent.rs.md`](agent.rs.md)
- [`rust/crates/domains/trade/src/agency/authority.rs.md`](authority.rs.md)
- [`rust/crates/domains/trade/src/agency/commission_references.rs.md`](commission_references.rs.md)
- [`rust/crates/domains/trade/src/agency/obligations.rs.md`](obligations.rs.md)

# Scalability

No semantic limit is imposed on eligible agency observations or child result collections. Bound operational work through configured budgets and retain explicit incomplete aggregate status rather than silently discard a child result.

# Determinism

Preserve the master-declared child identities and exact source scope, profile and revision. Same fixture and qualification evidence produces the same aggregate observation regardless of irrelevant result arrival order; semantic sequence is preserved.

# Resource safety

Implement later in safe Rust. Scope temporary fixture records and budget processing; cancellation releases unfinished work while preserving already qualified results. No live transactions or external operations are part of composition review.

# Errors

Return distinct outcomes for unavailable child, profile mismatch, incompatible record shape, incomplete evidence or exhausted resources. Missing required child evidence remains unresolved, not a successful empty child or substituted owner outcome.

# Serialization

Version agency composition profile, exact child identity and revision, result kind and owner evidence references. Keep typed amount, currency, unit and explicit presence independently; absent, invalid, explicit null and exact zero remain distinct when applicable.

# Testing

**Proposed; NotRun.** Family fixture: principal P1, agent A1, owner fee observation USD5. The explicit direct child set has 5 named references. Compare full set with variant missing `obligations.rs`; partial aggregate remains incomplete even if other results match. Require qualified owner outcome and matching revision for each applicable child; only documentary coverage is established here.
