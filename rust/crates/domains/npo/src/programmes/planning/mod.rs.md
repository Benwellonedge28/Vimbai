<!-- Src Programmes Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `intervention_plan.rs`, `needs_assessment.rs`, `programme_budget_binding.rs`, `programme_design.rs`, `resource_requirements.rs`, `theory_of_change.rs`. The pinned owner design declares `src/programmes/planning/mod.rs` at line 1126.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. Expose the mapped local interfaces: `intervention_plan.rs`, `needs_assessment.rs`, `programme_budget_binding.rs`, `programme_design.rs`, `resource_requirements.rs`, `theory_of_change.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `intervention_plan.rs`, `needs_assessment.rs`, `programme_budget_binding.rs`, `programme_design.rs`, `resource_requirements.rs`, `theory_of_change.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved programme scope and consented operational evidence
   ↓
Src Programmes Planning module boundary
   ↓
programme evaluation and safeguarding review
~~~

# Scalability

No semantic limit is imposed on eligible programmes / planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `EligibilityUnverified`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_revision`, `participant_ref`, `consent_scope`, `service_record_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A plan targets 100 people, 70 registered and 50 verified deliveries. Report three separate counts; a later revocation blocks identity export without erasing authorized aggregate history. In a synthetic composition fixture, import each previously qualified child (`intervention_plan.rs`, `needs_assessment.rs`, `programme_budget_binding.rs`, `programme_design.rs`, `resource_requirements.rs`, `theory_of_change.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
