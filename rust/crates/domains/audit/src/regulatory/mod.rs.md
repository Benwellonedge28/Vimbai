# Ownership

This file owns the regulatory module surface contract within Audit `regulatory`. Planned target `src/regulatory/mod.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 1737.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Expose only the mapped child interfaces from this root: `jurisdiction_reference.rs`, `regulatory_assessment.rs`, `regulatory_authority_reference.rs`, `regulatory_change_assessment.rs`, `regulatory_deadline_reference.rs`, `regulatory_evidence.rs`, `regulatory_exception.rs`, `regulatory_filing_reference.rs`, `regulatory_inspection.rs`, `regulatory_requirement_reference.rs`, `regulatory_scope.rs`. Importing them does not create an engagement or grant authority.

Compose only scoped supplied requirement assessments and separately qualified observations; a requirement or deadline label does not prove compliance.

# Integration

```text
qualified control requirements and sampled operating records
   ↓
regulatory module surface
   ↓
recorded audit assessments
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible regulatory module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): A synthetic requirement has approved design and no operating evidence; the facade returns NotRun effectiveness with the original scope and revision.

Apply [G](../../AUDIT-ACCEPTANCE-150.md#g) and check the regulatory module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
