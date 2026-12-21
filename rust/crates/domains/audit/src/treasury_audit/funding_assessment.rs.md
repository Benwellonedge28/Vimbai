# Ownership

This file owns the funding assessment contract within Audit `treasury_audit`. Planned target `src/treasury_audit/funding_assessment.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 2148.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep funding assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states.

Keep scheduled debt, actual settlement and modeled funding risk inputs separately qualified, with currency and cutoff explicit.

# Integration

```text
qualified business-domain and finance evidence owners
   ↓
funding assessment
   ↓
sector-specific assertion results
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible funding assessment inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Assess synthetic USD70 obligations against USD100 eligible resources while excluding an unverified USD50 forecast from actual funds; output assessment only, no transfer.

Original acceptance context: Apply [R](../../AUDIT-ACCEPTANCE-150.md#r) and check the funding assessment invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
