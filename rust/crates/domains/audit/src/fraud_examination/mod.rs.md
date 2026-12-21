# Ownership

This file owns the fraud examination module surface contract within Audit `fraud_examination`. Planned target `src/fraud_examination/mod.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 1865.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Expose only the mapped child interfaces from this root: `allegation.rs`, `allegation_assessment.rs`, `duplicate_transaction_examination.rs`, `evidence_corroboration.rs`, `examination_conclusion.rs`, `examination_plan.rs`, `financial_impact_reference.rs`, `fraud_indicator_reference.rs`, `journal_entry_examination.rs`, `management_override_assessment.rs`, `referral_reference.rs`, `related_party_examination.rs`, `suspected_irregularity.rs`. Importing them does not create an engagement or grant authority.

Compose scoped allegations, reviews, examination plans, and conclusions independently; an indicator reference cannot establish a supported conclusion.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
fraud examination module surface
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible fraud examination module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): A duplicate-record indicator is supplied, a review is planned and no conclusion evidence is observed; the facade shows an open review and no fraud finding.

Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the fraud examination module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
