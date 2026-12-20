<!-- Costing incremental accumulation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the incremental accumulation contract for Costing `cost_accumulation`. Planned target `src/cost_accumulation/incremental_accumulation.rs` appears in the pinned master at source line 783.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Capture exactly once per qualified source component and costing purpose; a correction references its predecessor. Source existence, capture acknowledgement and durable owner commitment are distinct. Carry incremental accumulation as a typed input or output of the declared cost accumulation contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
approved source-evidence owners
   ↓
Costing incremental accumulation contract
   ↓
cost accumulation and reporting
~~~

# Scalability

No semantic limit is imposed on legitimate incremental accumulation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceMissing`, `SourceConflict`, `DuplicateSource`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceRef`, `SourceRevision`, `ComponentId`, `BookId`, `Currency`, `ExactAmount`, `OperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for incremental accumulation from another Book or owner revision. The current incremental accumulation evidence must not qualify, even with equal values; neither record is rewritten.
