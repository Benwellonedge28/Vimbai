# Ownership

This file owns the planned `src/foundation/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Supply core storage vocabulary without monetary arithmetic, broker authority or dependency on specific consumers.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 420; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Supply core storage vocabulary without monetary arithmetic, broker authority or dependency on specific consumers. Bind authorized scope and the applicable `StoreId, ScopeKey, StableId, Revision, RecordedCut` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Foundation types retain stable identities and explicit unsupported state instead of provider-specific default semantics. Direct child contracts: `backend_identity.rs`, `checkpoint.rs`, `invariants.rs`, `operation_identity.rs`, `record_identity.rs`, `relationship_identity.rs`, `revision.rs`, `schema_identity.rs`, `sequence.rs`, `store_identity.rs`, `store_instance.rs`, `temporal_context.rs`, `transaction_identity.rs`.

# Integration

```text
Approved adapter request and immutable reference
   ↓
Database adapter foundation/mod
   ↓
Scope/revision-qualified object or stable lookup
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `RevisionConflict, NonComparableSequence or InvalidIdentity` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `StoreId, ScopeKey, StableId, Revision, RecordedCut` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Opaque provider capability absent and explicit false decode distinctly.

Run [DB110-06](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-06) plus positive/negative checks on the module rule: Supply core storage vocabulary without monetary arithmetic, broker authority or dependency on specific consumers. Verify exact expected scope and effects. New behavior remains NotRun.
