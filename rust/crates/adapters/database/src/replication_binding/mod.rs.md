# Ownership

This file owns the planned `src/replication_binding/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Consume replica lineage, provider cut and permission from qualified owners; transport arrival does not prove commit or refreshed authorization.

No implementation file exists at this planned path at the baseline.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 2442 for `rust/crates/adapters/database/src/replication_binding/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Consume replica lineage, provider cut and permission from qualified owners; transport arrival does not prove commit or refreshed authorization. Bind authorized scope and the applicable `DeviceId, SourceCut, OriginalEffectId, LeaseRevision, Outcome` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Expose exactly the direct owner interfaces replication_context.rs, change_identity.rs, change_record.rs, change_checkpoint.rs, change_stream.rs, committed_change_binding.rs, replica_position_binding.rs, replicated_write_binding.rs, replication_receipt.rs, replication_reconciliation.rs, replication_verification.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `change_checkpoint.rs.md`, `change_identity.rs.md`, `change_record.rs.md`, `change_stream.rs.md`, `committed_change_binding.rs.md`, `replica_position_binding.rs.md`, `replicated_write_binding.rs.md`, `replication_context.rs.md`, `replication_receipt.rs.md`, `replication_reconciliation.rs.md`, `replication_verification.rs.md`.

# Integration

```text
Accepted offline operation, replica update or lease reference
   ↓
Database adapter replication_binding/mod
   ↓
Current-authority qualified effect or quarantined item
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `StaleAuthority, IncompatibleReplay or UnresolvedSubmit` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `DeviceId, SourceCut, OriginalEffectId, LeaseRevision, Outcome` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/replication_binding against its 11 declared direct children; omitting replication_verification.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db110-09](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-09).

Run [DB110-09](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-09) plus positive/negative checks on the module rule: Consume replica lineage, provider cut and permission from qualified owners; transport arrival does not prove commit or refreshed authorization. Verify exact expected scope and effects. New behavior remains NotRun.
