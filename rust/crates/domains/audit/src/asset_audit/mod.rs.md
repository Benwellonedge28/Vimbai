<!-- Src Asset Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named asset audit module interfaces, including `asset_acquisition.rs`, `asset_conclusion.rs`, `asset_condition.rs`, `asset_disposal.rs`, `asset_existence.rs`, `asset_ownership.rs`, `asset_population.rs`, `contingent_liability_assessment.rs`, `contractual_evidence.rs`, `depreciation_assessment.rs`, `liability_completeness.rs`, `liability_conclusion.rs`, `liability_population.rs`, `maturity_assessment.rs`, `obligation_existence.rs`, `provision_assessment.rs`, `unrecorded_liability_search.rs`, `valuation_evidence.rs`. The pinned owner design declares `src/asset_audit/mod.rs` at line 2096.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Expose only the mapped child interfaces from this root: `asset_acquisition.rs`, `asset_conclusion.rs`, `asset_condition.rs`, `asset_disposal.rs`, `asset_existence.rs`, `asset_ownership.rs`, `asset_population.rs`, `contingent_liability_assessment.rs`, `contractual_evidence.rs`, `depreciation_assessment.rs`, `impairment_assessment.rs`, `liability_completeness.rs`, `liability_conclusion.rs`, `liability_population.rs`, `maturity_assessment.rs`, `obligation_existence.rs`, `provision_assessment.rs`, `unrecorded_liability_search.rs`, `valuation_evidence.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `asset_acquisition.rs`, `asset_conclusion.rs`, `asset_condition.rs`, `asset_disposal.rs`, `asset_existence.rs`, `asset_ownership.rs`, `asset_population.rs`, `contingent_liability_assessment.rs`, `contractual_evidence.rs`, `depreciation_assessment.rs`, `liability_completeness.rs`, `liability_conclusion.rs`, `liability_population.rs`, `maturity_assessment.rs`, `obligation_existence.rs`, `provision_assessment.rs`, `unrecorded_liability_search.rs`, `valuation_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Asset Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible asset audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An Inventory plan shows 10 dispatched and only 7 accepted; verify acceptance for 7 only. A label saying settled cannot qualify the remaining 3 or create any movement or journal. In a synthetic composition fixture, import each previously qualified child (`asset_acquisition.rs`, `asset_conclusion.rs`, `asset_condition.rs`, `asset_disposal.rs`, `asset_existence.rs`, `asset_ownership.rs`, `asset_population.rs`, `contingent_liability_assessment.rs`, `contractual_evidence.rs`, `depreciation_assessment.rs`, `liability_completeness.rs`, `liability_conclusion.rs`, `liability_population.rs`, `maturity_assessment.rs`, `obligation_existence.rs`, `provision_assessment.rs`, `unrecorded_liability_search.rs`, `valuation_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
