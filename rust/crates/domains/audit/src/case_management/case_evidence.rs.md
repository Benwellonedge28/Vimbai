# Ownership

This file owns the case evidence contract within Audit `case_management`. Planned target `src/case_management/case_evidence.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2901.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:2901](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2901).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Case evidence retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

**File-specific invariant:** Case metadata retains consented externally supplied evidence reference, edition and review result without copying underlying private content or assuming validity.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
case evidence
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible case evidence inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the case evidence invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Case C references the user-supplied invoice document E@1 reviewed, while E@2 is pending. Reader keeps both review statuses and never retrieves restricted raw contents.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#t`. This is design qualification only; execution and owner acceptance remain NotRun.
