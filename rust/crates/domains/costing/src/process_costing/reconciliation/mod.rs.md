<!-- Src Process Costing Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `equivalent_units_reference.rs`, `interprocess_reconciliation.rs`, `physical_flow_reconciliation.rs`, `process_cost_reconciliation.rs`. The pinned owner design declares `src/process_costing/reconciliation/mod.rs` at line 1145.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Reconcile physical movement before applying equivalent-unit methods. Preserve beginning WIP, transfers, completed units, normal and abnormal losses and closing WIP distinctly. Inventory owns movement and Accounting owns recognition. Declare only these mapped child interfaces: `equivalent_units_reference.rs`, `interprocess_reconciliation.rs`, `physical_flow_reconciliation.rs`, `process_cost_reconciliation.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `equivalent_units_reference.rs`, `interprocess_reconciliation.rs`, `physical_flow_reconciliation.rs`, `process_cost_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
production quantities, movement and completion evidence
   ↓
Src Process Costing Reconciliation module boundary
   ↓
production costing and inventory valuation candidates
~~~

# Scalability

No semantic limit is imposed on legitimate process costing / reconciliation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`PhysicalFlowMismatch`, `CompletionMissing`, `SplitBasisMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProcessRunId`, `StageId`, `PhysicalUnits`, `CompletionBasis`, `MethodRevision`, `InputCost`, `ResidualCost`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. 10 inputs with 7 completed, 2 closing WIP at 50%, 1 independently recorded loss reconcile to 10 physical units; the 2 WIP contribute 1 equivalent unit on the supplied basis, without stock write. In a synthetic composition fixture, import each previously qualified child (`equivalent_units_reference.rs`, `interprocess_reconciliation.rs`, `physical_flow_reconciliation.rs`, `process_cost_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
