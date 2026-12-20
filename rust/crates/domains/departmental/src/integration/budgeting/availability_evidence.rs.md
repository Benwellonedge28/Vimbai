<!-- Qualify availability evidence in departmental integration / budgeting; planned design only, no implementation claimed. -->

# Ownership

This file owns availability evidence administrative evidence status, stable source links and retained decisions in departmental integration / budgeting.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Read snapshot and revision for the precise budget line, period and currency; indication is not reservation. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / budgeting source references
   ↓
Qualify availability evidence in departmental integration / budgeting
   ↓
Authorized departmental integration / budgeting reviewer
~~~

# Scalability

Page by the stable availability evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior availability evidence readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `budget_ref`, `period`, `requested_amount`, `currency`, `owner_revision`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-A, verify the exact availability evidence evidence and independent status. **Planning, committee and workforce (NotRun).** Two departmental assignments for HR person P overlap 10:00–12:00; a 1.0 verified available unit cannot cover shares 0.6 and 0.5. At the former manager term end, a successor proposal without active appointment cannot approve. With 18 approved hours and a documented 36-hour schedule, qualified FTE is 0.5; withholding the schedule yields EvidenceMissing, not 1.0. Re-run at pinned revisions without altering earlier reports. Proposed test: active approved plan cannot be activated with a now-invalid dependency.
