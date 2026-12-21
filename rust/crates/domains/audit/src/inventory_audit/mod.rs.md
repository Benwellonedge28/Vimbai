<!-- Src Inventory Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named inventory audit module interfaces, including `count_observation.rs`, `count_reconciliation.rs`, `inventory_completeness.rs`, `inventory_conclusion.rs`, `inventory_condition.rs`, `inventory_cutoff.rs`, `inventory_existence.rs`, `inventory_ownership.rs`, `inventory_population.rs`, `inventory_valuation_reference.rs`, `obsolete_inventory_assessment.rs`, `physical_count_plan.rs`, `test_count.rs`. The pinned owner design declares `src/inventory_audit/mod.rs` at line 2057.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Expose only the mapped child interfaces from this root: `count_observation.rs`, `count_reconciliation.rs`, `inventory_completeness.rs`, `inventory_conclusion.rs`, `inventory_condition.rs`, `inventory_cutoff.rs`, `inventory_existence.rs`, `inventory_ownership.rs`, `inventory_population.rs`, `inventory_valuation_reference.rs`, `obsolete_inventory_assessment.rs`, `physical_count_plan.rs`, `test_count.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `count_observation.rs`, `count_reconciliation.rs`, `inventory_completeness.rs`, `inventory_conclusion.rs`, `inventory_condition.rs`, `inventory_cutoff.rs`, `inventory_existence.rs`, `inventory_ownership.rs`, `inventory_population.rs`, `inventory_valuation_reference.rs`, `obsolete_inventory_assessment.rs`, `physical_count_plan.rs`, `test_count.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Inventory Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible inventory audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [C](../../../inventory/INVENTORY-ACCEPTANCE-160.md#c) with this independently seeded, synthetic Audit assertion:

Compose count, custody and accepted inventory views without merging stages. Resolve 10 ordered, 9 dispatched, 8 arrived and 7 accepted with original child identities.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In a synthetic composition fixture, import each previously qualified child (`count_observation.rs`, `count_reconciliation.rs`, `inventory_completeness.rs`, `inventory_conclusion.rs`, `inventory_condition.rs`, `inventory_cutoff.rs`, `inventory_existence.rs`, `inventory_ownership.rs`, `inventory_population.rs`, `inventory_valuation_reference.rs`, `obsolete_inventory_assessment.rs`, `physical_count_plan.rs`, `test_count.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
