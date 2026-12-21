<!-- Costing estimate actual comparison contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the estimate actual comparison contract for Costing `estimated_costing`. Planned target `src/estimated_costing/estimate_actual_comparison.rs` appears in the pinned master at source line 1337.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Capture exactly once per qualified source component and costing purpose; a correction references its predecessor. Source existence, capture acknowledgement and durable owner commitment are distinct. Estimate actual comparison carries a declared scenario/base comparison. It must not appear as actual performance or a durable financial effect.

# Integration

~~~text
approved source-evidence owners
   ↓
Costing estimate actual comparison contract
   ↓
cost accumulation and reporting
~~~

# Scalability

No semantic limit is imposed on legitimate estimate actual comparison inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceMissing`, `SourceConflict`, `DuplicateSource`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceRef`, `SourceRevision`, `ComponentId`, `BookId`, `Currency`, `ExactAmount`, `OperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for estimate actual comparison from another Book or owner revision. The current estimate actual comparison evidence must not qualify, even with equal values; neither record is rewritten.
