# Ownership

This file owns assessment result for human_resources.

Exact planned placement: [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 966; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own autonomous hiring decisions, access grants, payroll execution or posting.

# Invariants

Planned module, absent at the pin. HUMAN-RESOURCES-DESIGN.md line 966 specifies src/selection/assessments/assessment_result.rs.

Required behavior: Retain criterion-level observations and no automated hiring result; restrict evidence viewers.

Reconciliation rule: Store the independently provided assessment-result document identity and revision, not an inferred assessment or recommendation.

# Integration

```text
authorized candidate, employer or assignment evidence
   ↓
assessment result for human_resources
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

Historical case `HD84-01` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1840; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy archived record has result reference R2 version 1 for assessment A1, no recommendation; read R2/A1 and recommendation missing.

HD84-01 (NotRun): Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.


---



### Revision 84: assessment result for human_resources

**Planned; NotRun.** See [HUMAN-RESOURCES-DESIGN.md](../../../HUMAN-RESOURCES-DESIGN.md), pinned blob `afe9af5a30a4f8db4cbcd383129e4b8860ff9401`, line 966.

Retain criterion-level observations and no automated hiring result; restrict evidence viewers.

Acceptance: HD84-01 (NotRun): Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.
