<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_benefit_plan_contract.rs`, `legacy_employee_reference.rs`, `legacy_enrolment_contract.rs`, `legacy_leave_accrual_contract.rs`, `legacy_leave_quantity_mapping.rs`, `legacy_payroll_evidence.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3561.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve exact original values, employee/plan IDs, time basis, historical coverage and all authoritative receipts. Reject ambiguous duration units, mismatched owner links and unknown IDs even with equal totals; leave old readers/writers qualified until controlled cutover. Expose these declared child interfaces: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_benefit_plan_contract.rs`, `legacy_employee_reference.rs`, `legacy_enrolment_contract.rs`, `legacy_leave_accrual_contract.rs`, `legacy_leave_quantity_mapping.rs`, `legacy_payroll_evidence.rs`. Importing them does not create a workforce record, grant access or execute an effect. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_benefit_plan_contract.rs`, `legacy_employee_reference.rs`, `legacy_enrolment_contract.rs`, `legacy_leave_accrual_contract.rs`, `legacy_leave_quantity_mapping.rs`, `legacy_payroll_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
pinned legacy payroll and HR evidence
   ↓
Src Compatibility interface composition
   ↓
approved migration gate
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `UnknownUnit`, `IdentityUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `SourceEdition`, `ExactOriginalValue`, `UnitBasis`, `MappingEdition`, `Cutoff`, `VerificationState`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two legacy balances of 1.75 are described with different or absent units. This does not prove equality; cutover blocks the ambiguous record and the legacy route remains active. For this module, compare closure over `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_benefit_plan_contract.rs`, `legacy_employee_reference.rs`, `legacy_enrolment_contract.rs`, `legacy_leave_accrual_contract.rs`, `legacy_leave_quantity_mapping.rs`, `legacy_payroll_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
