# Ownership

This file owns the audit case contract within Audit `case_management`. Planned target `src/case_management/audit_case.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2896.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:2896](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2896).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Keep the audit case value attached to the qualified investigations work record; presence alone does not cover another scope, assertion, period or status.

**File-specific invariant:** An ordinary stationery invoice review record identifies the case and distinct allegation, reviewed-evidence and finding statuses. Recording the case never establishes wrongdoing.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
audit case
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible audit case inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the audit case invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Case C opens on an inconsistent invoice note; separately reviewed conclusion missing. Reader shows open case and unresolved finding without financial or personal effects.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#t`. This is design qualification only; execution and owner acceptance remain NotRun.
