# Ownership

This file owns the offline module surface contract for Costing `offline`. Planned target `src/offline/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3030.

Exact planned location: [pinned master](../../COSTING-DESIGN.md) line 3030; design only, not implementation or execution evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Declare only these mapped child interfaces: `local_allocation.rs`, `local_cost_calculation.rs`, `local_cost_capture.rs`, `local_cost_model.rs`, `local_cost_rate_snapshot.rs`, `local_cost_reporting.rs`, `offline_costing_context.rs`, `offline_recovery.rs`, `pending_source_verification.rs`, `queued_integration_event.rs`, `stale_rate_detection.rs`. Registration does not execute work.

Reconciliation rule: Offline cost observation and accepted accounting effect are separate records with independent identifiers. Exact direct child contracts: `local_allocation.rs`, `local_cost_calculation.rs`, `local_cost_capture.rs`, `local_cost_model.rs`, `local_cost_rate_snapshot.rs`, `local_cost_reporting.rs`, `offline_costing_context.rs`, `offline_recovery.rs`, `pending_source_verification.rs`, `queued_integration_event.rs`, `stale_rate_detection.rs`.

# Integration

```text
scoped original operation and approved actor
   ↓
offline module surface
   ↓
durable costing and sync owner
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate offline module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic cost C1 observed offline is repeated at reconnection; original C1 stays one observation and no ledger receipt is inferred.

Use [S](../../COSTING-ACCEPTANCE-149.md#s) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
