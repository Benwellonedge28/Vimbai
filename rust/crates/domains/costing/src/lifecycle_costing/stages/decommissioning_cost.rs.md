<!-- Costing decommissioning cost contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the decommissioning cost contract for Costing `lifecycle_costing/stages`. Planned target `src/lifecycle_costing/stages/decommissioning_cost.rs` appears in the pinned master at source line 1390.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Carry decommissioning cost as a typed input or output of the declared lifecycle costing / stages contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Costing decommissioning cost contract
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate decommissioning cost inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for decommissioning cost from another Book or owner revision. The current decommissioning cost evidence must not qualify, even with equal values; neither record is rewritten.
