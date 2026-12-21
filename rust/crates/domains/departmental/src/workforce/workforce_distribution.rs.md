<!-- Qualify workforce distribution in departmental workforce; planned design only, no implementation claimed. -->

# Ownership

This file owns workforce distribution administrative evidence status, stable source links and retained decisions in departmental workforce.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Split accepted effort by effective membership and working interval without counting an employee twice in the same consolidated cohort. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped workforce source references
   ↓
Qualify workforce distribution in departmental workforce
   ↓
Authorized departmental workforce reviewer
~~~

# Scalability

Page by the stable workforce distribution identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior workforce distribution readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `person_ref`, `position_ref`, `valid_interval`, `accepted_hours`, `capacity_revision`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-A, verify the exact workforce distribution evidence and independent status. **Planning, committee and workforce (NotRun).** Two departmental assignments for HR person P overlap 10:00–12:00; a 1.0 verified available unit cannot cover shares 0.6 and 0.5. At the former manager term end, a successor proposal without active appointment cannot approve. With 18 approved hours and a documented 36-hour schedule, qualified FTE is 0.5; withholding the schedule yields EvidenceMissing, not 1.0. Re-run at pinned revisions without altering earlier reports. Proposed test: active approved plan cannot be activated with a now-invalid dependency.
