<!-- Src Production Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `conversion_cost_record.rs`, `manufacturing_overhead_record.rs`, `prime_cost_record.rs`, `production_cost_object.rs`, `production_cost_reconciliation.rs`, `production_cost_sheet.rs`, `production_cost_snapshot.rs`, `production_order_reference.rs`, `production_unit_cost.rs`, `total_production_cost.rs`. The pinned owner design declares `src/production_costing/mod.rs` at line 1626.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Reconcile physical movement before applying equivalent-unit methods. Preserve beginning WIP, transfers, completed units, normal and abnormal losses and closing WIP distinctly. Inventory owns movement and Accounting owns recognition. Declare only these mapped child interfaces: `conversion_cost_record.rs`, `manufacturing_overhead_record.rs`, `prime_cost_record.rs`, `production_cost_object.rs`, `production_cost_reconciliation.rs`, `production_cost_sheet.rs`, `production_cost_snapshot.rs`, `production_order_reference.rs`, `production_unit_cost.rs`, `total_production_cost.rs`. Registration does not execute work. Preserve child authority for `conversion_cost_record.rs`, `manufacturing_overhead_record.rs`, `prime_cost_record.rs`, `production_cost_object.rs`, `production_cost_reconciliation.rs`, `production_cost_sheet.rs`, `production_cost_snapshot.rs`, `production_order_reference.rs`, `production_unit_cost.rs`, `total_production_cost.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
production quantities, movement and completion evidence
   ↓
Src Production Costing composition contract
   ↓
production costing and inventory valuation candidates
~~~

# Scalability

No semantic limit is imposed on legitimate production costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`PhysicalFlowMismatch`, `CompletionMissing`, `SplitBasisMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProcessRunId`, `StageId`, `PhysicalUnits`, `CompletionBasis`, `MethodRevision`, `InputCost`, `ResidualCost`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** 10 inputs with 7 completed, 2 closing WIP at 50%, 1 independently recorded loss reconcile to 10 physical units; the 2 WIP contribute 1 equivalent unit on the supplied basis, without stock write. Independently exercise the boundary with `conversion_cost_record.rs`, `manufacturing_overhead_record.rs`, `prime_cost_record.rs`, `production_cost_object.rs`, `production_cost_reconciliation.rs`, `production_cost_sheet.rs`, `production_cost_snapshot.rs`, `production_order_reference.rs`, `production_unit_cost.rs`, `total_production_cost.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
