# Ownership

This file owns requirement matching for human_resources.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:963](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L963).

# Does not own

This file does not own autonomous hiring decisions, access grants, payroll execution or posting.

# Invariants

Planned module, absent at the pin. HUMAN-RESOURCES-DESIGN.md line 963 specifies src/selection/screening/requirement_matching.rs.

Required behavior: Explain each prerequisite evidence match and limitation without generating an autonomous ranking mandate.

**File-specific invariant:** Requirement-reference matching is an administrative consistency check between approved documented criteria and review edition, not automated candidate assessment or employment decision.

# Integration

```text
authorized candidate, employer or assignment evidence
   ↓
requirement matching for human_resources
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

HD84-01 (NotRun): Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.


---



### Revision 84: requirement matching for human_resources

**Planned; NotRun.** See [HUMAN-RESOURCES-DESIGN.md](../../../HUMAN-RESOURCES-DESIGN.md), pinned blob `afe9af5a30a4f8db4cbcd383129e4b8860ff9401`, line 963.

Explain each prerequisite evidence match and limitation without generating an autonomous ranking mandate.

Acceptance: HD84-01 (NotRun): Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.

**File-specific proposed acceptance (NotRun):** Toy requirement IDs R1 and R2 present in vacancy V@2; review checklist covers R1 only. Report incomplete review, no applicant ranking or rejection, NotRun.

Original acceptance trace: `HD84-01`. This is design qualification only; execution and owner acceptance remain NotRun.
