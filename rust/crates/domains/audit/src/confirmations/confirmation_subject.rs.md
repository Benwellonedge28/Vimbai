# Ownership

This file owns the confirmation subject contract within Audit `confirmations`. Planned target `src/confirmations/confirmation_subject.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 1351.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Keep the confirmation subject value attached to the qualified confirmations work record; presence alone does not cover another scope, assertion, period or status.

Subject specification preserves exact Book, immutable record key, as-of interval, amount/currency expectation and disclosed scope; it is not equivalent to selecting an amount or label.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
confirmation subject
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible confirmation subject inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic accounts share label Cash and amount USD12. Create subject for key B1 only; same-label B2 record cannot qualify B1 or be exposed in the request view.

Original acceptance context: Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the confirmation subject invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
