# Ownership

This file owns the forensic module surface contract within Audit `forensic`. Planned target `src/forensic/mod.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 1839.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Expose only the mapped child interfaces from this root: `alternative_explanation.rs`, `chronology.rs`, `conflicting_evidence.rs`, `financial_relationship_analysis.rs`, `forensic_engagement.rs`, `forensic_evidence.rs`, `forensic_finding.rs`, `forensic_report.rs`, `fund_flow_reference.rs`, `investigation_objective.rs`, `investigation_scope.rs`, `loss_estimation_reference.rs`, `transaction_reconstruction.rs`. Importing them does not create an engagement or grant authority.

Compose authorized inert record references, alternate explanations and reviewed findings without inferring occurrence from a hypothesis or invoking collection.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
forensic module surface
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible forensic module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): A synthetic chronology contains an allegation and an unanswered confirmation; the facade exposes the incomplete evidence separately and creates no finding.

Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the forensic module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
