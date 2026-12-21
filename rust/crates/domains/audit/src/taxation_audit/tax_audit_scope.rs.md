<!-- Tax Audit Scope; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax audit scope contract within Audit `taxation_audit`. Planned target `src/taxation_audit/tax_audit_scope.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2012. The pinned owner design declares `src/taxation_audit/tax_audit_scope.rs` at line 2012.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the tax audit scope value attached to the qualified taxation audit work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Tax Audit Scope
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible tax audit scope inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [A](../../../taxation/TAXATION-ACCEPTANCE-162.md#a) with this independently seeded, synthetic Audit assertion:

Freeze Book A, period P, jurisdiction J and edition E. A matching label from another Book or period does not broaden scope or evidence collection.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In the tax audit scope projection verify: Maintain the source owner’s lifecycle distinctions. No owner state changes when inspecting the result.
