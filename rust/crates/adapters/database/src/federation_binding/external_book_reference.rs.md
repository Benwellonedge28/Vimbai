<!-- Database external book reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/federation_binding/external_book_reference.rs` responsibility from the Database design. Keep remote authority, Book identity and source revision distinct from local Book ownership or membership. No implementation file exists at this planned path at the baseline.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Keep remote authority, Book identity and source revision distinct from local Book ownership or membership. Bind authorized scope and the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Approved external scope, origin and exchange request
   ↓
Database external book reference
   ↓
Isolated remote reference or reconciliation result
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `UnknownLineage, ScopeMismatch or ExchangeNotPermitted` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** **Federation / NotRun.** An external Book has the same display name as a local Book. Preserve distinct IDs; import only approved artifacts, never inherit grants or infer that a remote receipt is the local commit. Separately verify this external book reference read model reports unavailable rather than making an unqualified owner result appear complete.
