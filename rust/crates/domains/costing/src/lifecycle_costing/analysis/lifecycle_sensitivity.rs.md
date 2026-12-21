<!-- Costing lifecycle sensitivity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the lifecycle sensitivity contract for Costing `lifecycle_costing/analysis`. Planned target `src/lifecycle_costing/analysis/lifecycle_sensitivity.rs` appears in the pinned master at source line 1398.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. For lifecycle sensitivity, require the current permitted state, scoped approval and expected revision; acknowledgement is not an accepted transition.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Costing lifecycle sensitivity contract
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate lifecycle sensitivity inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped lifecycle sensitivity evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
