# Ownership

This file owns the investigation conclusion contract within Audit `investigations`. Planned target `src/investigations/investigation_conclusion.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 2892.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Keep investigation conclusion scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states.

Conclusions require explicit review and qualified scope, not mere completed data collection. Keep inconclusive distinct from cleared or confirmed.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
investigation conclusion
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible investigation conclusion inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): All requested synthetic invoices were collected but a bank callback is unresolved. Record inconclusive review, not missing-fraud proof, and no ledger modification.

Original acceptance context: Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the investigation conclusion invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
