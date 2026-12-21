# Ownership

This file owns the compliance / assessment module surface contract within Audit `compliance/assessment`. Planned target `src/compliance/assessment/mod.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1693.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:1693](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L1693).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Expose only the mapped child interfaces from this root: `applicability_assessment.rs`, `assessment_conclusion.rs`, `control_assessment.rs`, `evidence_assessment.rs`, `obligation_assessment.rs`, `requirement_mapping.rs`, `unresolved_requirement.rs`. Importing them does not create an engagement or grant authority.

**File-specific invariant:** The assessment facade only exposes the exact owner-master children (requirement_mapping, applicability_assessment, evidence_assessment, control_assessment, obligation_assessment, unresolved_requirement, assessment_conclusion); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `applicability_assessment.rs.md`, `assessment_conclusion.rs.md`, `control_assessment.rs.md`, `evidence_assessment.rs.md`, `obligation_assessment.rs.md`, `requirement_mapping.rs.md`, `unresolved_requirement.rs.md`.

# Integration

```text
qualified control requirements and sampled operating records
   ↓
compliance / assessment module surface
   ↓
recorded audit assessments
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible compliance / assessment module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [G](../../../AUDIT-ACCEPTANCE-150.md#g) and check the compliance / assessment module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated assessment contract fixture, enumerate exactly 7 direct child contracts (requirement_mapping, applicability_assessment, evidence_assessment, control_assessment, obligation_assessment, unresolved_requirement, assessment_conclusion); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
