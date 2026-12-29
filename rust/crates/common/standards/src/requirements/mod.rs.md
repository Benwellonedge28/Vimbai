## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Src Requirements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `alternative.rs`, `condition.rs`, `evidence_expectation.rs`, `exception.rs`, `normative_level.rs`, `obligation.rs`, `permission.rs`, `prohibition.rs`, `recommendation.rs`, `requirement.rs`, `requirement_group.rs`, `requirement_reference.rs`, `requirement_revision.rs`, `requirement_type.rs`, `verification_reference.rs`. The pinned owner design declares `src/requirements/mod.rs` at line 469.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Partial mappings are explicitly partial; acceptance evidence must be independently reviewed. A passed syntax check or mapping is not certification. Expose only the applicable mapped interfaces: `alternative.rs`, `condition.rs`, `evidence_expectation.rs`, `exception.rs`, `normative_level.rs`, `obligation.rs`, `permission.rs`, `prohibition.rs`, `recommendation.rs`, `requirement.rs`, `requirement_group.rs`, `requirement_reference.rs`, `requirement_revision.rs`, `requirement_type.rs`, `verification_reference.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `alternative.rs`, `condition.rs`, `evidence_expectation.rs`, `exception.rs`, `normative_level.rs`, `obligation.rs`, `permission.rs`, `prohibition.rs`, `recommendation.rs`, `requirement.rs`, `requirement_group.rs`, `requirement_reference.rs`, `requirement_revision.rs`, `requirement_type.rs`, `verification_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
source editions and approved reference mappings
   ↓
Src Requirements interface composition
   ↓
scoped conformance review
~~~

# Scalability

No semantic limit is imposed on eligible requirements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingPartial`, `RequirementUnverified`, `ConformanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_edition`, `target_edition`, `mapping_kind`, `requirement_ref`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Map 8 of 10 source requirements. Preserve two unresolved items and do not report complete conformance or automatically approve a submission. For this module, compare closure over `alternative.rs`, `condition.rs`, `evidence_expectation.rs`, `exception.rs`, `normative_level.rs`, `obligation.rs`, `permission.rs`, `prohibition.rs`, `recommendation.rs`, `requirement.rs`, `requirement_group.rs`, `requirement_reference.rs`, `requirement_revision.rs`, `requirement_type.rs`, `verification_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
