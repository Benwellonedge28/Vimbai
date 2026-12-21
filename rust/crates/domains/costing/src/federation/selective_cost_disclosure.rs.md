<!-- Costing selective cost disclosure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the selective cost disclosure contract for Costing `federation`. Planned target `src/federation/selective_cost_disclosure.rs` appears in the pinned master at source line 3092.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. For selective cost disclosure, require the current permitted state, scoped approval and expected revision; acknowledgement is not an accepted transition.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Costing selective cost disclosure contract
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate selective cost disclosure inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. Separate synthetic fixture: Compare an explicit exact zero selective cost disclosure from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.

## Placement boundary clarification (NotRun)

This is a federation read-side projection of ordinary costing report metadata only, not a write transition or replica finalization. A reviewed zero in a permitted report field is distinct from a withheld field; the receiver does not see withheld amounts or gain grants.

**Proposed synthetic fixture (NotRun):** Synthetic report has permitted exact zero unit cost and separately withheld total cost field. Reader returns zero and no withheld value or identifier, source report and owner receipts unchanged, no external transmission.
