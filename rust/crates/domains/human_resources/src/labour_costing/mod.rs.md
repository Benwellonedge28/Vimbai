<!-- Src Labour Costing composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and named canonical children `allocation_result_reference.rs`, `department_reference.rs`, `direct_labour_evidence.rs`, `indirect_labour_evidence.rs`, `labour_cost_object_reference.rs`, `labour_cost_requirement.rs`, `labour_time_driver.rs`, `payroll_cost_reference.rs`, `production_order_reference.rs`, `project_reference.rs`, `service_order_reference.rs`, `workforce_allocation_driver.rs`. The pinned owner design declares `src/labour_costing/mod.rs` at line 2484.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. Expose these declared child interfaces: `allocation_result_reference.rs`, `department_reference.rs`, `direct_labour_evidence.rs`, `indirect_labour_evidence.rs`, `labour_cost_object_reference.rs`, `labour_cost_requirement.rs`, `labour_time_driver.rs`, `payroll_cost_reference.rs`, `production_order_reference.rs`, `project_reference.rs`, `reconciliation.rs`, `service_order_reference.rs`, `workforce_allocation_driver.rs`. Importing them does not create a workforce record, grant access or execute an effect. Preserve child authority for `allocation_result_reference.rs`, `department_reference.rs`, `direct_labour_evidence.rs`, `indirect_labour_evidence.rs`, `labour_cost_object_reference.rs`, `labour_cost_requirement.rs`, `labour_time_driver.rs`, `payroll_cost_reference.rs`, `production_order_reference.rs`, `project_reference.rs`, `service_order_reference.rs`, `workforce_allocation_driver.rs`; declaring these interfaces does not accept any record or create an owner effect.

# Integration

~~~text
approved employment terms, time and expense evidence
   ↓
Src Labour Costing composition contract
   ↓
Payroll calculation and Costing attribution
~~~

# Scalability

No semantic limit is imposed on eligible labour costing module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnapproved`, `PayrollPeriodClosed`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `TermRevision`, `ApprovedTime`, `OperationId`, `Currency`, `PolicyEdition`, `PayrollSnapshot`, `AdjustmentRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Booked hours rise from 24 to 26 at USD 10/hour after close. Keep USD 240 gross unchanged in the original run and request a separate USD 20 gross adjustment through Payroll. Neither request proves settlement or posting. Independently exercise the boundary with `allocation_result_reference.rs`, `department_reference.rs`, `direct_labour_evidence.rs`, `indirect_labour_evidence.rs`, `labour_cost_object_reference.rs`, `labour_cost_requirement.rs`, `labour_time_driver.rs`, `payroll_cost_reference.rs`, `production_order_reference.rs`, `project_reference.rs`, `service_order_reference.rs`, `workforce_allocation_driver.rs`. Remove one prerequisite in synthetic setup: report incomplete data without substituting a sibling result or creating a source effect.
