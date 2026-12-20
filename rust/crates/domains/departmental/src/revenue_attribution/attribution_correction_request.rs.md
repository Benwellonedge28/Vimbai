<!-- Qualify attribution correction request in departmental revenue attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns attribution correction request administrative evidence status, stable source links and retained decisions in departmental revenue attribution.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Request a new attribution using prior result identity; no changes to original Accounting recognition. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped revenue attribution source references
   ↓
Qualify attribution correction request in departmental revenue attribution
   ↓
Authorized departmental revenue attribution reviewer
~~~

# Scalability

Page by the stable attribution correction request identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior attribution correction request readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `recognition_ref`, `attribution_revision`, `department_ref`, `exact_share`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-E, verify the exact attribution correction request evidence and independent status. **Financial attribution and shared performance (NotRun).** Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states.
