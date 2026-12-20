<!-- Cache consistency binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/integration/cache/cache_consistency_binding.rs` responsibility from the Database design. Tie cached result to scope, read cut and evidence freshness; cache validity does not prove authoritative commitment. The pinned owner design declares `src/integration/cache/cache_consistency_binding.rs` at line 2649.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Tie cached result to scope, read cut and evidence freshness; cache validity does not prove authoritative commitment. Bind authorized scope and the applicable `ComponentId, ScopeKey, OperationId, PolicyEpoch, EffectReceiptRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Owning platform component and verified storage context
   ↓
Cache consistency binding
   ↓
Qualified scoped component result
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `UnavailableBoundary, ScopeMismatch or StaleAuthority` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ComponentId, ScopeKey, OperationId, PolicyEpoch, EffectReceiptRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Cancel application work after provider submit. It remains unresolved until original effect lookup. Cache remains on last qualified cut; then update exactly once on the matching durable receipt. Module assertion: A cancellation after send leaves cache on its last proven cut, with pending refresh; matching original receipt changes the visible qualified cut exactly once.
