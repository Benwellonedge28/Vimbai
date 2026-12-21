<!-- Physical Count Plan; planned design only, no implementation claimed. -->

# Ownership

This file owns the physical count plan contract within Audit `inventory_audit`. Planned target `src/inventory_audit/physical_count_plan.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2059. The planned target `src/inventory_audit/physical_count_plan.rs` is declared in its pinned owner design, line 2059.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the physical count plan value attached to the qualified inventory audit work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Physical Count Plan
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible physical count plan inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [E](../../../inventory/INVENTORY-ACCEPTANCE-160.md#e) with this independently seeded, synthetic Audit assertion:

Approve the plan for location, lot population and cutoff before observation. An after-cutoff receipt does not change selected count items; approved plan alone is not an observed count.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In the physical count plan projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
