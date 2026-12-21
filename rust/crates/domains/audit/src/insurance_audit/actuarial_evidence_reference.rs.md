<!-- Actuarial Evidence Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial evidence reference contract within Audit `insurance_audit`. Planned target `src/insurance_audit/actuarial_evidence_reference.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2174. The pinned owner design declares `src/insurance_audit/actuarial_evidence_reference.rs` at line 2174.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Actuarial evidence reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Actuarial Evidence Reference
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible actuarial evidence reference inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [I06](../../../insurance/INSURANCE-ACCEPTANCE-164.md#i06) with this independently seeded, synthetic Audit assertion:

Link original USD75 estimate to its approved model inputs and date. A later assumption edition cannot overwrite its inputs or supply evidence for the original revision.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In the actuarial evidence reference projection verify: Maintain the source owner’s lifecycle distinctions. No owner state changes when inspecting the result.
