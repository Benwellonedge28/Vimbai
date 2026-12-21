<!-- Src Work In Progress interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `closing_wip_cost.rs`, `completion_percentage_reference.rs`, `current_wip_cost.rs`, `historical_wip_cost.rs`, `opening_wip_cost.rs`, `transferred_cost.rs`, `wip_adjustment_reference.rs`, `wip_cost_object.rs`, `wip_cost_reconciliation.rs`, `wip_cost_snapshot.rs`. The pinned owner design declares `src/work_in_progress/mod.rs` at line 1647.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reconcile physical movement before applying equivalent-unit methods. Preserve beginning WIP, transfers, completed units, normal and abnormal losses and closing WIP distinctly. Inventory owns movement and Accounting owns recognition. Declare only these mapped child interfaces: `closing_wip_cost.rs`, `completion_percentage_reference.rs`, `current_wip_cost.rs`, `historical_wip_cost.rs`, `opening_wip_cost.rs`, `transferred_cost.rs`, `wip_adjustment_reference.rs`, `wip_cost_object.rs`, `wip_cost_reconciliation.rs`, `wip_cost_snapshot.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `closing_wip_cost.rs`, `completion_percentage_reference.rs`, `current_wip_cost.rs`, `historical_wip_cost.rs`, `opening_wip_cost.rs`, `transferred_cost.rs`, `wip_adjustment_reference.rs`, `wip_cost_object.rs`, `wip_cost_reconciliation.rs`, `wip_cost_snapshot.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
production quantities, movement and completion evidence
   ↓
Src Work In Progress interface composition
   ↓
production costing and inventory valuation candidates
~~~

# Scalability

No semantic limit is imposed on legitimate work in progress module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`PhysicalFlowMismatch`, `CompletionMissing`, `SplitBasisMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProcessRunId`, `StageId`, `PhysicalUnits`, `CompletionBasis`, `MethodRevision`, `InputCost`, `ResidualCost`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. 10 inputs with 7 completed, 2 closing WIP at 50%, 1 independently recorded loss reconcile to 10 physical units; the 2 WIP contribute 1 equivalent unit on the supplied basis, without stock write. For this module, compare closure over `closing_wip_cost.rs`, `completion_percentage_reference.rs`, `current_wip_cost.rs`, `historical_wip_cost.rs`, `opening_wip_cost.rs`, `transferred_cost.rs`, `wip_adjustment_reference.rs`, `wip_cost_object.rs`, `wip_cost_reconciliation.rs`, `wip_cost_snapshot.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
