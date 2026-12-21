<!-- Qualify full time equivalent evidence in departmental workforce; planned design only, no implementation claimed. -->

# Ownership

This file owns full time equivalent evidence administrative evidence, qualification and original identity links in departmental workforce.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Require accepted hours and the matching full-time denominator schedule; split at schedule changes and never substitute headcount. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep full time equivalent evidence status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped workforce source references
   ↓
Qualify full time equivalent evidence in departmental workforce
   ↓
Authorized departmental workforce reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete full time equivalent evidence evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier full time equivalent evidence evidence untouched; never promote to a pass.

# Serialization

Versioned boundary fields: `person_ref`, `position_ref`, `valid_interval`, `accepted_hours`, `capacity_revision`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-A, prove exactly the full time equivalent evidence input and qualification status. **Planning, committee and workforce (NotRun).** Two departmental assignments for HR person P overlap 10:00–12:00; a 1.0 verified available unit cannot cover shares 0.6 and 0.5. At the former manager term end, a successor proposal without active appointment cannot approve. With 18 approved hours and a documented 36-hour schedule, qualified FTE is 0.5; withholding the schedule yields EvidenceMissing, not 1.0. Re-run at pinned revisions without altering earlier reports. Proposed test: active approved plan cannot be activated with a now-invalid dependency.
