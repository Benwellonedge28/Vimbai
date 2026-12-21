<!-- Costing contract cost accumulation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contract cost accumulation contract for Costing `contract_costing`. Planned target `src/contract_costing/contract_cost_accumulation.rs` appears in the pinned master at source line 1215.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Track direct, indirect and allocated components independently; support append-only corrections after controlled close. A job settlement is calculated by the existing calculation owner, not reimplemented in the domain. Estimated, completed and independently accepted objects are distinct. Carry contract cost accumulation as a typed input or output of the declared contract costing contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
approved work and captured cost components
   ↓
Costing contract cost accumulation contract
   ↓
job and service cost sheets
~~~

# Scalability

No semantic limit is imposed on legitimate contract cost accumulation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ObjectClosed`, `IncompleteCost`, `UnsupportedMethod`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ObjectId`, `ComponentId`, `QuantityUnit`, `SourceRevision`, `MethodRevision`, `OperationId`, `Status`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** An open job has USD 60 eligible cost. A late USD 15 authorized correction points to the closed run, preserves USD 60 history and supplies USD 75 on the new revision without repeating the original settlement. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for contract cost accumulation from another Book or owner revision. The current contract cost accumulation evidence must not qualify, even with equal values; neither record is rewritten.
