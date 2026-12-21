<!-- Src Lifecycle Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `lifecycle_cost_model.rs`, `lifecycle_cost_profile.rs`, `lifecycle_stage.rs`. The pinned owner design declares `src/lifecycle_costing/mod.rs` at line 1376.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Declare only these mapped child interfaces: `analysis/`, `lifecycle_cost_model.rs`, `lifecycle_cost_profile.rs`, `lifecycle_stage.rs`, `stages/`. Registration does not execute work. Preserve child authority for `lifecycle_cost_model.rs`, `lifecycle_cost_profile.rs`, `lifecycle_stage.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Src Lifecycle Costing composition contract
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate lifecycle costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Independently exercise the boundary with `lifecycle_cost_model.rs`, `lifecycle_cost_profile.rs`, `lifecycle_stage.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
