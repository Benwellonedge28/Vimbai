<!-- Evidence Requirements evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the evidence requirements verification fixture within Audit `tests/conformance`. Planned target `tests/conformance/evidence_requirements.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 3983. The pinned owner design declares `tests/conformance/evidence_requirements.rs` at line 3983.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Use synthetic, scoped fixture records for evidence requirements. Declare exact authorized initial state, expected status and independent observed evidence. No live provider, network target, financial write or unapproved action may be part of the fixture.

# Integration

~~~text
approved assertion definitions and audit evidence
   ↓
Evidence Requirements evidence boundary
   ↓
independently reviewable procedure outcomes
~~~

# Scalability

No semantic limit is imposed on eligible evidence requirements inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `NotRun`, `CriteriaUnavailable`, `InsufficientEvidence`, `ObservationMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** **NotRun.** Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun. At the evidence requirements boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use synthetic, scoped fixture records for evidence requirements. Compare the independent source result, not an inferred write.
