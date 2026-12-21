# Ownership

This file owns the investigations module surface contract within Audit `investigations`. Planned target `src/investigations/mod.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2882.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Expose only the mapped child interfaces from this root: `audit_case.rs`, `case_access_policy.rs`, `case_activity.rs`, `case_assignment.rs`, `case_classification.rs`, `case_closure.rs`, `case_evidence.rs`, `case_identity.rs`, `case_review.rs`, `case_status.rs`, `evidence_collection.rs`, `interview_reference.rs`, `investigation.rs`, `investigation_authority.rs`, `investigation_chronology.rs`, `investigation_conclusion.rs`, `investigation_finding.rs`, `investigation_hypothesis.rs`, `investigation_plan.rs`, `investigation_scope.rs`. Importing them does not create an engagement or grant authority.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
investigations module surface
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible investigations module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the investigations module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2882) declares this planned path. Nothing here asserts implemented behavior. Extend [T](../../AUDIT-ACCEPTANCE-150.md#t) using only scoped synthetic fixtures:

A synthetic engagement has an open confirmation with no independent answer. Keep Pending and preserve scoped chronology without asserting misconduct, clearance or a verified financial conclusion.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
