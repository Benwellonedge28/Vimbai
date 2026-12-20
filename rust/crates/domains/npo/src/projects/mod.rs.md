<!-- Src Projects interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completion_evidence.rs`, `implementation_status.rs`, `programme_reference.rs`, `project_budget_binding.rs`, `project_closeout.rs`, `project_cost_binding.rs`, `project_definition.rs`, `project_deliverable.rs`, `project_funding.rs`, `project_location.rs`, `project_milestone.rs`, `project_objective.rs`, `project_period.rs`, `project_registry.rs`, `project_scope.rs`. The pinned owner design declares `src/projects/mod.rs` at line 1157.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. Expose the mapped local interfaces: `completion_evidence.rs`, `implementation_status.rs`, `programme_reference.rs`, `project_budget_binding.rs`, `project_closeout.rs`, `project_cost_binding.rs`, `project_definition.rs`, `project_deliverable.rs`, `project_funding.rs`, `project_location.rs`, `project_milestone.rs`, `project_objective.rs`, `project_period.rs`, `project_registry.rs`, `project_scope.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `completion_evidence.rs`, `implementation_status.rs`, `programme_reference.rs`, `project_budget_binding.rs`, `project_closeout.rs`, `project_cost_binding.rs`, `project_definition.rs`, `project_deliverable.rs`, `project_funding.rs`, `project_location.rs`, `project_milestone.rs`, `project_objective.rs`, `project_period.rs`, `project_registry.rs`, `project_scope.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved programme scope and consented operational evidence
   ↓
Src Projects interface composition
   ↓
programme evaluation and safeguarding review
~~~

# Scalability

No semantic limit is imposed on eligible projects module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `EligibilityUnverified`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_revision`, `participant_ref`, `consent_scope`, `service_record_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A plan targets 100 people, 70 registered and 50 verified deliveries. Report three separate counts; a later revocation blocks identity export without erasing authorized aggregate history. For this module, compare closure over `completion_evidence.rs`, `implementation_status.rs`, `programme_reference.rs`, `project_budget_binding.rs`, `project_closeout.rs`, `project_cost_binding.rs`, `project_definition.rs`, `project_deliverable.rs`, `project_funding.rs`, `project_location.rs`, `project_milestone.rs`, `project_objective.rs`, `project_period.rs`, `project_registry.rs`, `project_scope.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
