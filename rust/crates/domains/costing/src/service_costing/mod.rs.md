<!-- Src Service Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `customer_service_cost.rs`, `service_capacity_cost.rs`, `service_contract_cost.rs`, `service_cost_model.rs`, `service_cost_object.rs`, `service_cost_reconciliation.rs`, `service_cost_sheet.rs`, `service_delivery_cost.rs`, `service_profitability.rs`, `service_resource_usage.rs`, `service_unit_cost.rs`. The pinned owner design declares `src/service_costing/mod.rs` at line 1182.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Track direct, indirect and allocated components independently; support append-only corrections after controlled close. A job settlement is calculated by the existing calculation owner, not reimplemented in the domain. Estimated, completed and independently accepted objects are distinct. Declare only these mapped child interfaces: `customer_service_cost.rs`, `service_capacity_cost.rs`, `service_contract_cost.rs`, `service_cost_model.rs`, `service_cost_object.rs`, `service_cost_reconciliation.rs`, `service_cost_sheet.rs`, `service_delivery_cost.rs`, `service_profitability.rs`, `service_resource_usage.rs`, `service_unit_cost.rs`. Registration does not execute work. Preserve child authority for `customer_service_cost.rs`, `service_capacity_cost.rs`, `service_contract_cost.rs`, `service_cost_model.rs`, `service_cost_object.rs`, `service_cost_reconciliation.rs`, `service_cost_sheet.rs`, `service_delivery_cost.rs`, `service_profitability.rs`, `service_resource_usage.rs`, `service_unit_cost.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
approved work and captured cost components
   ↓
Src Service Costing composition contract
   ↓
job and service cost sheets
~~~

# Scalability

No semantic limit is imposed on legitimate service costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ObjectClosed`, `IncompleteCost`, `UnsupportedMethod`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ObjectId`, `ComponentId`, `QuantityUnit`, `SourceRevision`, `MethodRevision`, `OperationId`, `Status`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** An open job has USD 60 eligible cost. A late USD 15 authorized correction points to the closed run, preserves USD 60 history and supplies USD 75 on the new revision without repeating the original settlement. Independently exercise the boundary with `customer_service_cost.rs`, `service_capacity_cost.rs`, `service_contract_cost.rs`, `service_cost_model.rs`, `service_cost_object.rs`, `service_cost_reconciliation.rs`, `service_cost_sheet.rs`, `service_delivery_cost.rs`, `service_profitability.rs`, `service_resource_usage.rs`, `service_unit_cost.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
