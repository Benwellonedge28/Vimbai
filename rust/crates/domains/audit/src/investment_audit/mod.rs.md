<!-- Src Investment Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named investment audit module interfaces, including `acquisition_assessment.rs`, `custody_confirmation.rs`, `disposal_assessment.rs`, `fair_value_assessment.rs`, `holding_existence.rs`, `impairment_assessment.rs`, `instrument_reference.rs`, `investment_conclusion.rs`, `investment_income_assessment.rs`, `investment_population.rs`, `ownership_assessment.rs`, `performance_evidence.rs`. The pinned owner design declares `src/investment_audit/mod.rs` at line 2116.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Expose only the mapped child interfaces from this root: `acquisition_assessment.rs`, `custody_confirmation.rs`, `disposal_assessment.rs`, `fair_value_assessment.rs`, `holding_existence.rs`, `impairment_assessment.rs`, `instrument_reference.rs`, `investment_conclusion.rs`, `investment_income_assessment.rs`, `investment_population.rs`, `ownership_assessment.rs`, `performance_evidence.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `acquisition_assessment.rs`, `custody_confirmation.rs`, `disposal_assessment.rs`, `fair_value_assessment.rs`, `holding_existence.rs`, `impairment_assessment.rs`, `instrument_reference.rs`, `investment_conclusion.rs`, `investment_income_assessment.rs`, `investment_population.rs`, `ownership_assessment.rs`, `performance_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Investment Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible investment audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D139-A](../../../investment/INVESTMENT-ACCEPTANCE-139.md#d139-a) with this independently seeded, synthetic Audit assertion:

Compose holding identity, occurrence and valuation outputs by exact issue and venue. Missing one child fact must remain visible and cannot be replaced by a same-named holding.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In a synthetic composition fixture, import each previously qualified child (`acquisition_assessment.rs`, `custody_confirmation.rs`, `disposal_assessment.rs`, `fair_value_assessment.rs`, `holding_existence.rs`, `impairment_assessment.rs`, `instrument_reference.rs`, `investment_conclusion.rs`, `investment_income_assessment.rs`, `investment_population.rs`, `ownership_assessment.rs`, `performance_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
