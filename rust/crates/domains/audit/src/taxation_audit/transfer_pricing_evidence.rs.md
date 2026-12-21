<!-- Transfer Pricing Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the transfer pricing evidence contract within Audit `taxation_audit`. Planned target `src/taxation_audit/transfer_pricing_evidence.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2022. The pinned owner design declares `src/taxation_audit/transfer_pricing_evidence.rs` at line 2022.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Transfer pricing evidence retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Transfer Pricing Evidence
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible transfer pricing evidence inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D](../../../taxation/TAXATION-ACCEPTANCE-162.md#d) with this independently seeded, synthetic Audit assertion:

Equal comparables under synthetic incompatible method editions cannot support one conclusion. Retain separate provenance and require supervised review; no actual tax determination.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In the transfer pricing evidence projection verify: Maintain the source owner’s lifecycle distinctions. No owner state changes when inspecting the result.
