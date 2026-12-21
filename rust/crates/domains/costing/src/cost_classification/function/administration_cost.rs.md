<!-- Costing administration cost contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the administration cost contract for Costing `cost_classification/function`. Planned target `src/cost_classification/function/administration_cost.rs` appears in the pinned master at source line 586.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Record each classification axis independently. Traceable and controllable are not financial-recognition statuses. An unclassified cost remains visible; a classification update is a new version. Carry administration cost as a typed input or output of the declared cost classification / function contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
source costs and classification policy
   ↓
Costing administration cost contract
   ↓
cost analysis and eligible model inputs
~~~

# Scalability

No semantic limit is imposed on legitimate administration cost inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ClassificationUnknown`, `AxisMismatch`, `PolicyStale`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `CostRecordId`, `ClassificationAxis`, `PolicyRevision`, `EffectivePeriod`, `ClassificationStatus`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** A factory lease is fixed on the behaviour axis but indirect on traceability; applying one dimension must not replace the other or force an accounting treatment. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for administration cost from another Book or owner revision. The current administration cost evidence must not qualify, even with equal values; neither record is rewritten.
