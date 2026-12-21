# Ownership

This file owns the planned `src/evidence/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Compose evidence inventory and state without replacing owning documents, approval or accounting records.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 2585; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Compose evidence inventory and state without replacing owning documents, approval or accounting records. Require exact Project/Book scope and applicable `EvidenceRef, EvidenceKind, ExactRevision, ItemId, VerifiedCut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Evidence inventory counts unique evidence IDs at an exact revision rather than counting presentation duplicates or treating a reference as verified. Explicit child contracts: `acceptance_evidence.rs`, `approval_evidence.rs`, `baseline_evidence.rs`, `change_evidence.rs`, `chronology.rs`, `closure_evidence.rs`, `delivery_evidence.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `financial_outcome_reference.rs`, `handover_evidence.rs`, `inspection_evidence.rs`, `milestone_evidence.rs`, `progress_evidence.rs`, `project_charter_evidence.rs`, `timesheet_evidence.rs`, `verification.rs`.

# Integration

```text
Qualified source records and independent approved observations
   ↓
Projects evidence/mod
   ↓
Scoped verified Project evidence or blocker
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `UnverifiedEvidence, MissingRequiredItem or ScopeMismatch`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `EvidenceRef, EvidenceKind, ExactRevision, ItemId, VerifiedCut` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific acceptance (NotRun): Given two display entries of evidence E1 rev 2 and one missing E2 reference, project inventory shows one available evidence record and one missing record.

Run [PRJ113-05](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-05) plus focused positive and refusal tests for the module rule: Compose evidence inventory and state without replacing owning documents, approval or accounting records. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
