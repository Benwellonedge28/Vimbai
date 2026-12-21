<!-- Src Service Delivery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `geographic_service_gap.rs`, `resource_delivery_gap.rs`, `resource_input_reference.rs`, `service_coverage.rs`, `service_definition.rs`, `service_delivery_unit.rs`, `service_outcome.rs`, `service_output.rs`, `service_population.rs`, `service_quality_reference.rs`, `service_standard.rs`, `unit_cost_reference.rs`, `verification.rs`. The pinned owner design declares `src/service_delivery/mod.rs` at line 1804.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep grant or benefit eligibility separate from an award, delivered service and verified expense. No automated eligibility inferred from a profile. Protect identifying details and keep target, estimate, observed value and absent data explicit. Expose these declared child interfaces: `geographic_service_gap.rs`, `resource_delivery_gap.rs`, `resource_input_reference.rs`, `service_coverage.rs`, `service_definition.rs`, `service_delivery_unit.rs`, `service_outcome.rs`, `service_output.rs`, `service_population.rs`, `service_quality_reference.rs`, `service_standard.rs`, `unit_cost_reference.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `geographic_service_gap.rs`, `resource_delivery_gap.rs`, `resource_input_reference.rs`, `service_coverage.rs`, `service_definition.rs`, `service_delivery_unit.rs`, `service_outcome.rs`, `service_output.rs`, `service_population.rs`, `service_quality_reference.rs`, `service_standard.rs`, `unit_cost_reference.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved programme, workforce, eligibility and measurement evidence
   ↓
Src Service Delivery interface composition
   ↓
programme performance and accountability
~~~

# Scalability

No semantic limit is imposed on eligible service delivery module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityPending`, `ObservationMissing`, `DisclosureBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProgrammeId`, `BeneficiaryScope`, `InstrumentRevision`, `MetricEdition`, `EvaluationCutoff`, `QuantityUnit`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A planned 100 deliveries and qualified evidence for 73 produce 73 observed, with a separately marked coverage gap. No claim of achieved target and no individual beneficiary details in a public summary. For this module, compare closure over `geographic_service_gap.rs`, `resource_delivery_gap.rs`, `resource_input_reference.rs`, `service_coverage.rs`, `service_definition.rs`, `service_delivery_unit.rs`, `service_outcome.rs`, `service_output.rs`, `service_population.rs`, `service_quality_reference.rs`, `service_standard.rs`, `unit_cost_reference.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
