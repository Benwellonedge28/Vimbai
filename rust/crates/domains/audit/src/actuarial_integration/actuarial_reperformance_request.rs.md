# Ownership

This file owns the actuarial reperformance request contract within Audit `actuarial_integration`. Planned target `src/actuarial_integration/actuarial_reperformance_request.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 3137.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Verify independently qualified evidence without copying calculation engines or deciding legal duties. Keep the actuarial reperformance request value attached to the qualified actuarial integration work record; presence alone does not cover another scope, assertion, period or status.

An inert reperformance request records expected model edition and basis separately from any result returned by the owner.

# Integration

```text
sector references and qualified model/methodology owners
   ↓
actuarial reperformance request
   ↓
specialist assurance review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible actuarial reperformance request inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `BoundaryMismatch`, `MethodUnavailable`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `SectorProfile`, `SourceSnapshot`, `MethodEdition`, `MeasurementUnit`, `UncertaintyRef`, `Assessment`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): A request identifies edition E1 and USD100 result to compare; an absent response gives NotRun rather than agreement.

Apply [S](../../AUDIT-ACCEPTANCE-150.md#s) and check the actuarial reperformance request invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
