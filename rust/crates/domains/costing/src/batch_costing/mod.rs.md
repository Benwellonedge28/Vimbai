<!-- Src Batch Costing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_cost_object.rs`, `batch_cost_reconciliation.rs`, `batch_cost_sheet.rs`, `batch_production_cost.rs`, `batch_setup_cost.rs`, `batch_size_analysis.rs`, `batch_unit_cost.rs`, `contract_completion_estimate.rs`, `contract_cost_accumulation.rs`, `contract_cost_object.rs`, `contract_cost_reconciliation.rs`, `contract_cost_sheet.rs`, `contract_loss_signal.rs`, `contract_variation_reference.rs`, `cost_to_complete.rs`, `earned_value_reference.rs`, `expected_contract_margin.rs`, `milestone_cost.rs`, `project_actual_cost.rs`, `project_completion_cost.rs`, `project_cost_object.rs`, `project_cost_reconciliation.rs`, `project_cost_structure.rs`, `project_estimated_cost.rs`, `work_package_cost.rs`. The pinned owner design declares `src/batch_costing/mod.rs` at line 1224.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Track direct, indirect and allocated components independently; support append-only corrections after controlled close. A job settlement is calculated by the existing calculation owner, not reimplemented in the domain. Estimated, completed and independently accepted objects are distinct. Declare only these mapped child interfaces: `batch_cost_object.rs`, `batch_cost_reconciliation.rs`, `batch_cost_sheet.rs`, `batch_production_cost.rs`, `batch_setup_cost.rs`, `batch_size_analysis.rs`, `batch_unit_cost.rs`, `contract_completion_estimate.rs`, `contract_cost_accumulation.rs`, `contract_cost_object.rs`, `contract_cost_reconciliation.rs`, `contract_cost_sheet.rs`, `contract_loss_signal.rs`, `contract_variation_reference.rs`, `cost_to_complete.rs`, `earned_value_reference.rs`, `expected_contract_margin.rs`, `milestone_cost.rs`, `project_actual_cost.rs`, `project_completion_cost.rs`, `project_cost_object.rs`, `project_cost_reconciliation.rs`, `project_cost_structure.rs`, `project_estimated_cost.rs`, `work_package_cost.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `batch_cost_object.rs`, `batch_cost_reconciliation.rs`, `batch_cost_sheet.rs`, `batch_production_cost.rs`, `batch_setup_cost.rs`, `batch_size_analysis.rs`, `batch_unit_cost.rs`, `contract_completion_estimate.rs`, `contract_cost_accumulation.rs`, `contract_cost_object.rs`, `contract_cost_reconciliation.rs`, `contract_cost_sheet.rs`, `contract_loss_signal.rs`, `contract_variation_reference.rs`, `cost_to_complete.rs`, `earned_value_reference.rs`, `expected_contract_margin.rs`, `milestone_cost.rs`, `project_actual_cost.rs`, `project_completion_cost.rs`, `project_cost_object.rs`, `project_cost_reconciliation.rs`, `project_cost_structure.rs`, `project_estimated_cost.rs`, `work_package_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved work and captured cost components
   ↓
Src Batch Costing interface composition
   ↓
job and service cost sheets
~~~

# Scalability

No semantic limit is imposed on legitimate batch costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ObjectClosed`, `IncompleteCost`, `UnsupportedMethod`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ObjectId`, `ComponentId`, `QuantityUnit`, `SourceRevision`, `MethodRevision`, `OperationId`, `Status`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An open job has USD 60 eligible cost. A late USD 15 authorized correction points to the closed run, preserves USD 60 history and supplies USD 75 on the new revision without repeating the original settlement. For this module, compare closure over `batch_cost_object.rs`, `batch_cost_reconciliation.rs`, `batch_cost_sheet.rs`, `batch_production_cost.rs`, `batch_setup_cost.rs`, `batch_size_analysis.rs`, `batch_unit_cost.rs`, `contract_completion_estimate.rs`, `contract_cost_accumulation.rs`, `contract_cost_object.rs`, `contract_cost_reconciliation.rs`, `contract_cost_sheet.rs`, `contract_loss_signal.rs`, `contract_variation_reference.rs`, `cost_to_complete.rs`, `earned_value_reference.rs`, `expected_contract_margin.rs`, `milestone_cost.rs`, `project_actual_cost.rs`, `project_completion_cost.rs`, `project_cost_object.rs`, `project_cost_reconciliation.rs`, `project_cost_structure.rs`, `project_estimated_cost.rs`, `work_package_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
