<!-- Src Process Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `process_cost_accumulation.rs`, `process_cost_model.rs`, `process_cost_object.rs`, `process_cost_sheet.rs`, `process_stage.rs`, `process_stage_relationship.rs`, `transferred_in_cost.rs`, `transferred_out_cost.rs`. The pinned owner design declares `src/process_costing/mod.rs` at line 1119.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Reconcile physical movement before applying equivalent-unit methods. Preserve beginning WIP, transfers, completed units, normal and abnormal losses and closing WIP distinctly. Inventory owns movement and Accounting owns recognition. Declare only these mapped child interfaces: `losses/`, `methods/`, `process_cost_accumulation.rs`, `process_cost_model.rs`, `process_cost_object.rs`, `process_cost_sheet.rs`, `process_stage.rs`, `process_stage_relationship.rs`, `reconciliation/`, `transferred_in_cost.rs`, `transferred_out_cost.rs`. Registration does not execute work. Preserve child authority for `process_cost_accumulation.rs`, `process_cost_model.rs`, `process_cost_object.rs`, `process_cost_sheet.rs`, `process_stage.rs`, `process_stage_relationship.rs`, `transferred_in_cost.rs`, `transferred_out_cost.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
production quantities, movement and completion evidence
   ↓
Src Process Costing composition contract
   ↓
production costing and inventory valuation candidates
~~~

# Scalability

No semantic limit is imposed on legitimate process costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`PhysicalFlowMismatch`, `CompletionMissing`, `SplitBasisMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProcessRunId`, `StageId`, `PhysicalUnits`, `CompletionBasis`, `MethodRevision`, `InputCost`, `ResidualCost`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** 10 inputs with 7 completed, 2 closing WIP at 50%, 1 independently recorded loss reconcile to 10 physical units; the 2 WIP contribute 1 equivalent unit on the supplied basis, without stock write. Independently exercise the boundary with `process_cost_accumulation.rs`, `process_cost_model.rs`, `process_cost_object.rs`, `process_cost_sheet.rs`, `process_stage.rs`, `process_stage_relationship.rs`, `transferred_in_cost.rs`, `transferred_out_cost.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
