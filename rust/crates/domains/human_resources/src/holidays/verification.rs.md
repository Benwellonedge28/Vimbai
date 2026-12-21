<!-- Holiday calendar evidence at cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns verification administrative evidence status, stable source links and retained decisions in human resources holidays.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Verification retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped holidays source references
   ↓
Holiday calendar evidence at cutoff
   ↓
Authorized human resources holidays reviewer
~~~

# Scalability

Page by the stable verification identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Original Rev176 §D is the governing scenario. New module-specific negative case (proposed): Two synthetic schedule rows display 1 January, but one cites calendar C1 revision 3 and the other cites C2. A C1-only holiday calendar reference cannot qualify the C2 roster row. Preserve captured duration and leave holiday classification unverified for C2.
