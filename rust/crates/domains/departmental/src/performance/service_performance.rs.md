<!-- Qualify service performance in departmental performance; planned design only, no implementation claimed. -->

# Ownership

This file owns service performance administrative evidence status, stable source links and retained decisions in departmental performance.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Derive from accepted observations and SLA obligations only; pending disputed units are explicit. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped performance source references
   ↓
Qualify service performance in departmental performance
   ↓
Authorized departmental performance reviewer
~~~

# Scalability

Page by the stable service performance identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior service performance readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `definition_revision`, `period`, `value`, `unit`, `coverage`, `source_refs`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-E, verify the exact service performance evidence and independent status. **Financial attribution and shared performance (NotRun).** Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states.
