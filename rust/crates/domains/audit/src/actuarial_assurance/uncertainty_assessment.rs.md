# Ownership

This file owns the uncertainty assessment contract within Audit `actuarial_assurance`. Planned target `src/actuarial_assurance/uncertainty_assessment.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2228.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Verify independently qualified evidence without copying calculation engines or deciding legal duties. Keep uncertainty assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states.

A reported uncertainty interval and missing input have independent representation and cannot substitute for each other.

# Integration

```text
sector references and qualified model/methodology owners
   ↓
uncertainty assessment
   ↓
specialist assurance review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible uncertainty assessment inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `BoundaryMismatch`, `MethodUnavailable`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `SectorProfile`, `SourceSnapshot`, `MethodEdition`, `MeasurementUnit`, `UncertaintyRef`, `Assessment`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): A financial estimate includes USD90 to USD110 bounds but lacks one required source observation; the evidence inventory remains incomplete.

Apply [S](../../AUDIT-ACCEPTANCE-150.md#s) and check the uncertainty assessment invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
