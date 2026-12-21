# Ownership

This file owns the planned `src/portability/export/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Generate scoped versioned inventory with exact typed records and provenance, without implicit credentials, secret material or grants.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2804; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Generate scoped versioned inventory with exact typed records and provenance, without implicit credentials, secret material or grants. Bind authorized scope and the applicable `SourceId, TargetId, MigrationRevision, ScopeKey, ManifestRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Export facade keeps content inventory, relationship inventory and actual export coverage independent of receipt status. Direct child contracts: `content_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `export_snapshot.rs`, `record_export.rs`, `relationship_export.rs`, `streaming_export.rs`.

# Integration

```text
Authorized source manifest and target candidate route
   ↓
Database adapter portability/export/mod
   ↓
Independent reconciliation or staged activation
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `IdentityCollision, OrphanReference or ActivationBlocked` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `SourceId, TargetId, MigrationRevision, ScopeKey, ManifestRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Synthetic content export complete, relationship inventory pending; report partial rather than complete.

Run [DB110-08](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-08) plus positive/negative checks on the module rule: Generate scoped versioned inventory with exact typed records and provenance, without implicit credentials, secret material or grants. Verify exact expected scope and effects. New behavior remains NotRun.
