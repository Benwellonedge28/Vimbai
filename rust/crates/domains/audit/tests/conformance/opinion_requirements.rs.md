# Ownership

This file owns the opinion requirements verification fixture within Audit `tests/conformance`. Planned target `tests/conformance/opinion_requirements.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 3984.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Use synthetic, scoped fixture records for opinion requirements. Declare exact authorized initial state, expected status and independent observed evidence. No live provider, network target, financial write or unapproved action may be part of the fixture.

Opinion output must distinguish sufficient evidence and approved qualified review from incomplete cases and keep different stages independently testable.

# Integration

```text
approved assertion definitions and audit evidence
   ↓
opinion requirements
   ↓
independently reviewable procedure outcomes
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible opinion requirements inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `NotRun`, `CriteriaUnavailable`, `InsufficientEvidence`, `ObservationMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Supply a completed synthetic engagement with one required source missing and confirm opinion remains unissued or qualified according to explicit rule, never unmodified automatically.

Original acceptance context: Apply [D](../../AUDIT-ACCEPTANCE-150.md#d) and check the opinion requirements invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
