# Ownership

This file owns the planned `src/indexing/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Expose indexed lookups without promoting query optimization into authority; preserve correct fallback or explicit unsupported query.

No implementation file exists at this planned path at the baseline.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1739; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Expose indexed lookups without promoting query optimization into authority; preserve correct fallback or explicit unsupported query. Bind authorized scope and the applicable `ScopeKey, QueryShapeId, SnapshotId, SortKey, CursorRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Index catalogue revision and logical query result revision are separately reported; unsupported indexing cannot silently truncate result semantics. Exact direct child contracts: `index_capabilities.rs`, `index_definition.rs`, `index_registry.rs`, `maintenance/mod.rs`, `planning/mod.rs`, `types/mod.rs`.

# Integration

```text
Authorized typed query and candidate index/read cut
   ↓
Database adapter indexing/mod
   ↓
Scoped exact page or explicit incomplete result
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `InvalidExpression, SnapshotExpired or PermissionChanged` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ScopeKey, QueryShapeId, SnapshotId, SortKey, CursorRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Requested equality lookup with no qualified matching index returns explicit unsupported or full equivalent result for records A and B, never only A.

Run [DB110-11](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-11) plus positive/negative checks on the module rule: Expose indexed lookups without promoting query optimization into authority; preserve correct fallback or explicit unsupported query. Verify exact expected scope and effects. New behavior remains NotRun.
