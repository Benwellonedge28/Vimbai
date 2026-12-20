<!-- Costing model validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the model validation contract for Costing `cost_behaviour`. Planned target `src/cost_behaviour/model_validation.rs` appears in the pinned master at source line 732.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Record each classification axis independently. Traceable and controllable are not financial-recognition statuses. An unclassified cost remains visible; a classification update is a new version. Model validation is scoped and versioned; approval and activation are explicit, and replacement must preserve past reads.

# Integration

~~~text
source costs and classification policy
   ↓
Costing model validation contract
   ↓
cost analysis and eligible model inputs
~~~

# Scalability

No semantic limit is imposed on legitimate model validation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ClassificationUnknown`, `AxisMismatch`, `PolicyStale`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `CostRecordId`, `ClassificationAxis`, `PolicyRevision`, `EffectivePeriod`, `ClassificationStatus`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** A factory lease is fixed on the behaviour axis but indirect on traceability; applying one dimension must not replace the other or force an accounting treatment. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped model validation evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
