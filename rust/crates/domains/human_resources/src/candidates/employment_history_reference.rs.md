# Ownership

This file owns employment history reference for human_resources.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 941; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own autonomous hiring decisions, access grants, payroll execution or posting.

# Invariants

Planned module, absent at the pin. HUMAN-RESOURCES-DESIGN.md line 941 specifies src/candidates/employment_history_reference.rs.

Required behavior: Reference consent-qualified source evidence instead of copying full records into review views.

Reconciliation rule: An opaque supplied work-history document identifier and edition remain distinct from any verified review record, without assessing qualifications.

# Integration

```text
authorized candidate, employer or assignment evidence
   ↓
employment history reference for human_resources
   ↓
authorized HR or independent employment consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

Historical case `HD84-02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1841; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy profile C1 references history H1 version 2 and no review evidence; read H1 version 2, review unknown.

HD84-02 (NotRun): Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.


---



### Revision 84: employment history reference for human_resources

**Planned; NotRun.** See [HUMAN-RESOURCES-DESIGN.md](../../HUMAN-RESOURCES-DESIGN.md), pinned blob `afe9af5a30a4f8db4cbcd383129e4b8860ff9401`, line 941.

Reference consent-qualified source evidence instead of copying full records into review views.

Acceptance: HD84-02 (NotRun): Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.
