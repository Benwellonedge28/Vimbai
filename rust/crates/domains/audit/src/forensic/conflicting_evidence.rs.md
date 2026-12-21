# Ownership

This file owns the conflicting evidence contract within Audit `forensic`. Planned target `src/forensic/conflicting_evidence.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 1848.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. For conflicting evidence, reconcile the original operation ID and exact authorizing scope before repeating work. A delivery receipt or stopped worker alone cannot confirm a durable audited effect.

Record incompatible approved accounting evidence with scopes and preservation of both original references; competing evidence is not resolved automatically by coincident totals.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
conflicting evidence
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible conflicting evidence inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): For two synthetic invoice copies bearing USD10 versus USD100, retain both source IDs and unresolved status with no finding automatically accepted.

Original acceptance context: Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the conflicting evidence invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
