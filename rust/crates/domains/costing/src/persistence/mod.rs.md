# Ownership

This file owns the persistence module surface contract for Costing `persistence`. Planned target `src/persistence/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 2946.

Exact planned location: [pinned master](../../COSTING-DESIGN.md) line 2946; design only, not implementation or execution evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Declare only these mapped child interfaces: `allocation_repository.rs`, `atomic_operation_contract.rs`, `cost_centre_repository.rs`, `cost_driver_repository.rs`, `cost_element_repository.rs`, `cost_model_repository.rs`, `cost_object_repository.rs`, `cost_pool_repository.rs`, `cost_rate_repository.rs`, `cost_record_repository.rs`, `cost_snapshot_repository.rs`, `evidence_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `streaming_query.rs`, `variance_repository.rs`. Registration does not execute work.

Reconciliation rule: Costing persistence contracts preserve original owner record identity and revision; planned calculations do not count as persisted evidence. Exact direct child contracts: `allocation_repository.rs`, `atomic_operation_contract.rs`, `cost_centre_repository.rs`, `cost_driver_repository.rs`, `cost_element_repository.rs`, `cost_model_repository.rs`, `cost_object_repository.rs`, `cost_pool_repository.rs`, `cost_rate_repository.rs`, `cost_record_repository.rs`, `cost_snapshot_repository.rs`, `evidence_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `streaming_query.rs`, `variance_repository.rs`.

# Integration

```text
scoped original operation and approved actor
   ↓
persistence module surface
   ↓
durable costing and sync owner
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate persistence module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): C1 has prior committed rev1 and proposed rev2 with unknown outcome; read committed rev1 and unknown proposal separately.

Use [S](../../COSTING-ACCEPTANCE-149.md#s) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
