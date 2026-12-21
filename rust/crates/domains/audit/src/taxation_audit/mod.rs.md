<!-- Src Taxation Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named taxation audit module interfaces, including `deferred_tax_assessment.rs`, `income_tax_assessment.rs`, `indirect_tax_assessment.rs`, `tax_audit_scope.rs`, `tax_calculation_reference.rs`, `tax_obligation_reference.rs`, `tax_payment_assessment.rs`, `tax_reconciliation.rs`, `tax_registration_reference.rs`, `tax_return_assessment.rs`, `taxation_conclusion.rs`, `transfer_pricing_evidence.rs`, `withholding_tax_assessment.rs`. The pinned owner design declares `src/taxation_audit/mod.rs` at line 2011.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Expose only the mapped child interfaces from this root: `deferred_tax_assessment.rs`, `income_tax_assessment.rs`, `indirect_tax_assessment.rs`, `tax_audit_scope.rs`, `tax_calculation_reference.rs`, `tax_obligation_reference.rs`, `tax_payment_assessment.rs`, `tax_reconciliation.rs`, `tax_registration_reference.rs`, `tax_return_assessment.rs`, `taxation_conclusion.rs`, `transfer_pricing_evidence.rs`, `withholding_tax_assessment.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `deferred_tax_assessment.rs`, `income_tax_assessment.rs`, `indirect_tax_assessment.rs`, `tax_audit_scope.rs`, `tax_calculation_reference.rs`, `tax_obligation_reference.rs`, `tax_payment_assessment.rs`, `tax_reconciliation.rs`, `tax_registration_reference.rs`, `tax_return_assessment.rs`, `taxation_conclusion.rs`, `transfer_pricing_evidence.rs`, `withholding_tax_assessment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Taxation Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible taxation audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [H](../../../taxation/TAXATION-ACCEPTANCE-162.md#h) with this independently seeded, synthetic Audit assertion:

Compose current rule coverage, taxpayer-scoped occurrence and unavailable obligation population. Return incomplete with the distinct results; importing the module performs no filing or provider activity.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In a synthetic composition fixture, import each previously qualified child (`deferred_tax_assessment.rs`, `income_tax_assessment.rs`, `indirect_tax_assessment.rs`, `tax_audit_scope.rs`, `tax_calculation_reference.rs`, `tax_obligation_reference.rs`, `tax_payment_assessment.rs`, `tax_reconciliation.rs`, `tax_registration_reference.rs`, `tax_return_assessment.rs`, `taxation_conclusion.rs`, `transfer_pricing_evidence.rs`, `withholding_tax_assessment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
