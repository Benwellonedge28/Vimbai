<!-- Src Payroll Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named payroll audit module interfaces, including `allowance_assessment.rs`, `benefits_assessment.rs`, `deduction_assessment.rs`, `employee_existence_assessment.rs`, `employment_terms_assessment.rs`, `overtime_assessment.rs`, `payroll_authorisation.rs`, `payroll_conclusion.rs`, `payroll_population.rs`, `payroll_reconciliation.rs`, `salary_assessment.rs`. The pinned owner design declares `src/payroll_audit/mod.rs` at line 2035.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Expose only the mapped child interfaces from this root: `allowance_assessment.rs`, `benefits_assessment.rs`, `deduction_assessment.rs`, `employee_existence_assessment.rs`, `employment_terms_assessment.rs`, `overtime_assessment.rs`, `payroll_authorisation.rs`, `payroll_conclusion.rs`, `payroll_population.rs`, `payroll_reconciliation.rs`, `salary_assessment.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `allowance_assessment.rs`, `benefits_assessment.rs`, `deduction_assessment.rs`, `employee_existence_assessment.rs`, `employment_terms_assessment.rs`, `overtime_assessment.rs`, `payroll_authorisation.rs`, `payroll_conclusion.rs`, `payroll_population.rs`, `payroll_reconciliation.rs`, `salary_assessment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Payroll Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible payroll audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [C](../../AUDIT-ACCEPTANCE-150.md#c) with this independently seeded, synthetic Audit assertion:

Compose qualified employee occurrence and unresolved deduction trace with original child results. No overall complete status or payroll service call on an incomplete composition.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In a synthetic composition fixture, import each previously qualified child (`allowance_assessment.rs`, `benefits_assessment.rs`, `deduction_assessment.rs`, `employee_existence_assessment.rs`, `employment_terms_assessment.rs`, `overtime_assessment.rs`, `payroll_authorisation.rs`, `payroll_conclusion.rs`, `payroll_population.rs`, `payroll_reconciliation.rs`, `salary_assessment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
