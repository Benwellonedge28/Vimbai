# compliance.rs

**Contract:** TRUST5-006 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/compliance.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Retain Book-scoped event/version semantics and attach exact authorized frontier to derived lineage/integrity views.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditFrontierIncomplete prevents complete continuity claim.

## Acceptance fixture TRUST5-006-A1

Missing event cannot be replaced by another Book event or count as verified history.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled implementation contract: Qualify version history read coverage

### Ownership

This file owns scoped version history observations and qualification labels for the existing reader.

### Does not own

This file does not own cryptographic primitives, evidence alteration, external opinions or source-record mutation.

### Invariants

Pinned version_history takes a Book-scoped list bounded to 500 before filtering both resource type and ID and sorting by version; its response lacks a completeness claim. Preserve existing view; a qualified candidate requires a documented scoped cutoff, explicitly verified terminal version, and independent completeness proof, not merely returned rows.

### Integration

~~~text
Audit Book scope, resource type, resource ID and original evidence cut
   ↓
Qualify version history read coverage
   ↓
Authorized audit version history reader
~~~

### Scalability

For qualified scans use scoped cursor and enforce explicit evidence budget; never promote capped legacy view.

### Determinism

Keep resource-type filter and source version ordering scoped; same-resource ID doesn't prove same type.

### Resource safety

Exclude unrelated evidence and return no private contents via diagnostics.

### Errors

IncompleteHistory or ScopeMismatch prevents certification without mutating old records.

### Serialization

Versioned resource type, ID, scope, recorded cutoff, returned versions and optional coverage proof.

### Testing

**Proposed; NotRun.** Original profile case ASX13: equal imported history counts with one unmapped opinion basis do not qualify cutover. Rev176 H: page 501 scoped records and show legacy output alone does not prove complete readback or terminal continuity; a known gap remains incomplete.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/audit/src/compliance/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `assessment/mod.rs.md`, `compliance_assessment.rs.md`, `compliance_context.rs.md`, `compliance_criteria.rs.md`, `compliance_evidence.rs.md`, `compliance_exception.rs.md`, `compliance_gap.rs.md`, `compliance_obligation_reference.rs.md`, `compliance_requirement.rs.md`, `compliance_status.rs.md`, `legacy/mod.rs.md`, `monitoring/mod.rs.md`. Expose the 12 planned compliance assessment interfaces, preserving distinction between configured design and observed operation. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the compliance module surface contract within Audit `compliance`. Planned target `src/compliance/mod.rs` appears in the [pinned master](../AUDIT-DESIGN.md) at source line 1681.

### Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

### Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Expose only the mapped child interfaces from this root: `assessment/`, `compliance_assessment.rs`, `compliance_context.rs`, `compliance_criteria.rs`, `compliance_evidence.rs`, `compliance_exception.rs`, `compliance_gap.rs`, `compliance_obligation_reference.rs`, `compliance_requirement.rs`, `compliance_status.rs`, `legacy/`, `monitoring/`. Importing them does not create an engagement or grant authority. Keep the [existing flat root](compliance.rs) active as the only root until a compatibility-tested atomic move. Existing public imports and wire responses must remain available.

### Integration

```text
qualified control requirements and sampled operating records
   ↓
compliance module surface
   ↓
recorded audit assessments
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

### Scalability

No semantic limit is imposed on eligible compliance module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

### Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

### Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

### Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

### Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

### Testing

Apply [G](../AUDIT-ACCEPTANCE-150.md#g) and check the compliance module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy approved control C1 with zero sampled operations; operating effectiveness remains NotRun, not pass. Existing legacy response retained.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#g`.
