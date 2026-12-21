<!-- Deferred Tax Assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns the deferred tax assessment contract within Audit `taxation_audit`. Planned target `src/taxation_audit/deferred_tax_assessment.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2021. The pinned owner design declares `src/taxation_audit/deferred_tax_assessment.rs` at line 2021.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep deferred tax assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Deferred Tax Assessment
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible deferred tax assessment inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [B](../../../taxation/TAXATION-ACCEPTANCE-162.md#b) with this independently seeded, synthetic Audit assertion:

Synthetic approved owner data has USD100 carrying basis, USD60 tax basis and an approved 0.10 rate. Evidence supports reviewing USD4; remove tax-basis evidence and require unverified, without choosing tax treatment or posting.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In the deferred tax assessment projection verify: Maintain the source owner’s lifecycle distinctions. No owner state changes when inspecting the result.
