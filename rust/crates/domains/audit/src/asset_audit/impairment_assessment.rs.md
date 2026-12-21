# Ownership

This file owns the impairment assessment contract within Audit `asset_audit`. Planned target `src/asset_audit/impairment_assessment.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 2091.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep impairment assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states.

Audit impairment evidence compares exact scoped carrying amount and independently approved recoverability inputs. It does not recognize impairment or post an adjustment.

# Integration

```text
qualified business-domain and finance evidence owners
   ↓
impairment assessment
   ↓
sector-specific assertion results
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible impairment assessment inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): For synthetic carrying amount USD100 and approved recoverable estimate USD80 under compatible basis, record USD20 assessment difference only. Remove valuation approval and leave the amount unqualified without posting.

Original acceptance context: Apply [R](../../AUDIT-ACCEPTANCE-150.md#r) and check the impairment assessment invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
