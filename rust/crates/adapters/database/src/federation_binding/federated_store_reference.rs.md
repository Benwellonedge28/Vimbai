# Ownership

This file owns the planned `src/federation_binding/federated_store_reference.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Resolve approved peer route and scope without transmitting raw credentials or enabling unapproved cross-deployment access.

No implementation file exists at this planned path at the baseline.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2552; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Resolve approved peer route and scope without transmitting raw credentials or enabling unapproved cross-deployment access. Bind authorized scope and the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Preserve distinct opaque store and deployment references; display label cannot establish shared identity.

# Integration

```text
Approved external scope, origin and exchange request
   ↓
Database adapter federation_binding/federated_store_reference
   ↓
Isolated remote reference or reconciliation result
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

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

File-specific proposed acceptance (NotRun): Two supplied store references ST1 and ST2 share display label 'Archive'; catalogue retains the distinct IDs.

Run [DB110-05](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-05) plus positive/negative checks on the module rule: Resolve approved peer route and scope without transmitting raw credentials or enabling unapproved cross-deployment access. Verify exact expected scope and effects. New behavior remains NotRun.
