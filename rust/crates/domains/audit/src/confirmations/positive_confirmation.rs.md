# Ownership

This file owns the positive confirmation contract within Audit `confirmations`. Planned target `src/confirmations/positive_confirmation.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 1355.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Keep the positive confirmation value attached to the qualified confirmations work record; presence alone does not cover another scope, assertion, period or status.

A qualified positive confirmation requires explicit scoped response from the authorized confirming party; complete match across amount, currency and cutoff is necessary, not just any reply.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
positive confirmation
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible positive confirmation inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Return qualified signed-off internal response for synthetic account B1 USD70 P1 and accept matched evidence; replace currency with EUR and verify nonmatch even though 70 is unchanged.

Original acceptance context: Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the positive confirmation invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
