<!-- Duplicate Source Detection evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned duplicate source detection verification for Costing `tests/cost_capture`. Planned target `tests/cost_capture/duplicate_source_detection.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3745. The pinned owner design declares `tests/cost_capture/duplicate_source_detection.rs` at line 3745.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Capture exactly once per qualified source component and costing purpose; a correction references its predecessor. Source existence, capture acknowledgement and durable owner commitment are distinct. For duplicate source detection, inspect the original operation and payload before resuming. Match the durable outcome and prevent repeated effects; changed payload under the same ID conflicts.

# Integration

~~~text
approved source-evidence owners
   ↓
Duplicate Source Detection evidence boundary
   ↓
cost accumulation and reporting
~~~

# Scalability

No semantic limit is imposed on legitimate duplicate source detection inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceMissing`, `SourceConflict`, `DuplicateSource`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceRef`, `SourceRevision`, `ComponentId`, `BookId`, `Currency`, `ExactAmount`, `OperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again. At the duplicate source detection boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Source existence, capture acknowledgement and durable owner commitment are distinct. Compare the independent source result, not an inferred write.
