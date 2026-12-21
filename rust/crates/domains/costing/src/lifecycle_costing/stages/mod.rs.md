<!-- Stages module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the lifecycle costing / stages module surface contract for Costing `lifecycle_costing/stages`. Planned target `src/lifecycle_costing/stages/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 1382. The pinned owner design declares `src/lifecycle_costing/stages/mod.rs` at line 1382.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Separate observed consumption, service acceptance, financial allocation and economic effect. Preserve units, quantity and source decision. A lifecycle estimate, emissions figure or physical retirement cannot establish a financial entry. Declare only these mapped child interfaces: `acquisition_cost.rs`, `decommissioning_cost.rs`, `design_cost.rs`, `disposal_cost.rs`, `implementation_cost.rs`, `maintenance_cost.rs`, `operating_cost.rs`, `replacement_cost.rs`, `research_cost.rs`. Registration does not execute work. Verify these unchanged named child design contracts: `acquisition_cost.rs`, `decommissioning_cost.rs`, `disposal_cost.rs`, `implementation_cost.rs`, `maintenance_cost.rs`, `operating_cost.rs`, `replacement_cost.rs`, `research_cost.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
measurement, time, inventory, asset and lifecycle evidence owners
   ↓
Stages module composition
   ↓
cost attribution and qualified candidates
~~~

# Scalability

No semantic limit is imposed on legitimate lifecycle costing / stages module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`EvidenceMissing`, `UnsupportedBasis`, `MeasureConflict`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OwnerRef`, `SourceRevision`, `ComponentId`, `MeasurementUnit`, `ExactAmount`, `Currency`, `StageId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delivery shows 10 dispatched, 7 accepted and cost USD 2 per accepted unit under the fixture contract. USD 14 is eligible cost; the unresolved 3 are not treated as accepted nor posted. Exercise `acquisition_cost.rs`, `decommissioning_cost.rs`, `disposal_cost.rs`, `implementation_cost.rs`, `maintenance_cost.rs`, `operating_cost.rs`, `replacement_cost.rs`, `research_cost.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
