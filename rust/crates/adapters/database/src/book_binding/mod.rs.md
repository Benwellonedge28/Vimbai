# Ownership

This file owns the planned storage responsibility of `src/book_binding/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Compose storage bindings for all six Books through the same scoped ports and never default unknown profiles to Personal.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 2046; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Compose storage bindings for all six Books through the same scoped ports and never default unknown profiles to Personal. Intake the applicable `BookId, ScopeKey, ComponentId, GenerationId, AuthorityRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Book record references preserve explicit Book ID and observed storage namespace rather than display name. Direct child contracts: `book_checkpoint_binding.rs`, `book_component_registry_binding.rs`, `book_export_binding.rs`, `book_identity_binding.rs`, `book_import_binding.rs`, `book_restore_binding.rs`, `book_scope_binding.rs`, `book_snapshot_binding.rs`, `book_storage_contract.rs`, `book_storage_manifest.rs`, `book_storage_verification.rs`.

# Integration

```text
Books policy and component inventory
   ↓
Database adapter book_binding/mod
   ↓
Books storage receipt or staged snapshot
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `WrongBook, MissingComponent or ActivationNotAuthorized` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `BookId, ScopeKey, ComponentId, GenerationId, AuthorityRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two Books named Personal have distinct IDs; expect records remain separately scoped.

Run [DB107-02](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-02) and a focused positive/negative check for the module rule: Compose storage bindings for all six Books through the same scoped ports and never default unknown profiles to Personal. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
