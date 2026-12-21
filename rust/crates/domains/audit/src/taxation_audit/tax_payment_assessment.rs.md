<!-- Tax Payment Assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax payment assessment contract within Audit `taxation_audit`. Planned target `src/taxation_audit/tax_payment_assessment.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2017. The pinned owner design declares `src/taxation_audit/tax_payment_assessment.rs` at line 2017.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep tax payment assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Tax Payment Assessment
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible tax payment assessment inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [F](../../../taxation/TAXATION-ACCEPTANCE-162.md#f) with this independently seeded, synthetic Audit assertion:

Against USD10 due, USD6 observed but not applied leaves USD10 due. A matching application receipt leaves USD4 once; replay or wrong-obligation evidence cannot reduce it further.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In the tax payment assessment projection verify: Maintain the source owner’s lifecycle distinctions. No owner state changes when inspecting the result.
