<!-- Qualify responsibility centres in departmental persistence / repositories; planned design only, no implementation claimed. -->

# Ownership

This file owns responsibility centres administrative evidence status, stable source links and retained decisions in departmental persistence / repositories.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Preserve historical association and effective dates without editing Accounting dimensions. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped persistence / repositories source references
   ↓
Qualify responsibility centres in departmental persistence / repositories
   ↓
Authorized departmental persistence / repositories reviewer
~~~

# Scalability

Page by the stable responsibility centres identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior responsibility centres readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `record_id`, `scope`, `revision`, `valid_interval`, `source_refs`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-G, verify the exact responsibility centres evidence and independent status. **Durable recovery and migration (NotRun).** Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot.
