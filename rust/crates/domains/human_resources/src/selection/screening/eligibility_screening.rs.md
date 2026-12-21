# Ownership

This file owns eligibility screening for human_resources.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:961](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L961).

# Does not own

This file does not own autonomous hiring decisions, access grants, payroll execution or posting.

# Invariants

Planned module, absent at the pin. HUMAN-RESOURCES-DESIGN.md line 961 specifies src/selection/screening/eligibility_screening.rs.

Required behavior: Provide reviewable evidence flags only; unknown or erroneous source records need human resolution, not automatic exclusion.

**File-specific invariant:** Eligibility screening metadata records only human-reviewed requirement references and explicit review status; do not automatically decide eligibility or infer protected characteristics.

# Integration

```text
authorized candidate, employer or assignment evidence
   ↓
eligibility screening for human_resources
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



### Revision 84: eligibility screening for human_resources

**Planned; NotRun.** See [HUMAN-RESOURCES-DESIGN.md](../../../HUMAN-RESOURCES-DESIGN.md), pinned blob `afe9af5a30a4f8db4cbcd383129e4b8860ff9401`, line 961.

Provide reviewable evidence flags only; unknown or erroneous source records need human resolution, not automatic exclusion.

Acceptance: HD84-01 (NotRun): Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-14 (NotRun): Export workforce cost report with no raw candidate or payroll authorization. Expected: Return permitted aggregates only, no applicant dossier or protected pay fields.

**File-specific proposed acceptance (NotRun):** Toy vacancy requirement is listed, reviewer result absent. Return review pending, no candidate classification, rejection, hire or payroll record, NotRun.

Original acceptance trace: `HD84-01`. This is design qualification only; execution and owner acceptance remain NotRun.
