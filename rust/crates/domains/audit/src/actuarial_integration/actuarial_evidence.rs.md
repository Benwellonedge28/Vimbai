# Ownership

This file owns the actuarial evidence contract within Audit `actuarial_integration`. Planned target `src/actuarial_integration/actuarial_evidence.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 3139.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Verify independently qualified evidence without copying calculation engines or deciding legal duties. Actuarial evidence retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

An imported valuation evidence reference retains its original scoped record and provenance independently of amount.

# Integration

```text
sector references and qualified model/methodology owners
   ↓
actuarial evidence
   ↓
specialist assurance review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible actuarial evidence inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `BoundaryMismatch`, `MethodUnavailable`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `SectorProfile`, `SourceSnapshot`, `MethodEdition`, `MeasurementUnit`, `UncertaintyRef`, `Assessment`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Two records each show USD100 but only one refers to requested plan P; the other is not admitted as evidence for P.

Apply [S](../../AUDIT-ACCEPTANCE-150.md#s) and check the actuarial evidence invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
