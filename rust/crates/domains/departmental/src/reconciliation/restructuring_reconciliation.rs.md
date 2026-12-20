<!-- Qualify restructuring reconciliation in departmental reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns restructuring reconciliation administrative evidence status, stable source links and retained decisions in departmental reconciliation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Track owner-applied outcomes by migration plan revision; partial activation remains visible. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped reconciliation source references
   ↓
Qualify restructuring reconciliation in departmental reconciliation
   ↓
Authorized departmental reconciliation reviewer
~~~

# Scalability

Page by the stable restructuring reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior restructuring reconciliation readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `source_ref`, `owner_ref`, `expected_revision`, `discrepancy_kind`, `observed_at`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-G, verify the exact restructuring reconciliation evidence and independent status. **Durable recovery and migration (NotRun).** Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot.
