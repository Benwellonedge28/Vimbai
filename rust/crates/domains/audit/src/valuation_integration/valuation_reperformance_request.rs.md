<!-- Valuation Reperformance Request; planned design only, no implementation claimed. -->

# Ownership

This file owns the valuation reperformance request contract within Audit `valuation_integration`. Planned target `src/valuation_integration/valuation_reperformance_request.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 3148. The pinned owner design declares `src/valuation_integration/valuation_reperformance_request.rs` at line 3148.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Verify independently qualified evidence without copying calculation engines or deciding legal duties. Keep the valuation reperformance request value attached to the qualified valuation integration work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
sector references and qualified model/methodology owners
   ↓
Valuation Reperformance Request
   ↓
specialist assurance review
~~~

# Scalability

No semantic limit is imposed on eligible valuation reperformance request inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `BoundaryMismatch`, `MethodUnavailable`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `SectorProfile`, `SourceSnapshot`, `MethodEdition`, `MeasurementUnit`, `UncertaintyRef`, `Assessment`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A measured zero and a missing environmental reading remain distinct; a model estimate must be labelled as such and does not fill the evidence gap unless an approved method expressly authorizes that qualified treatment. File-specific assertion: Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Use synthetic typed records only; verify no owner mutation is inferred from this result.
