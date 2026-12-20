<!-- Qualify internal service reconciliation in departmental reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns internal service reconciliation administrative evidence, qualification and original identity links in departmental reconciliation.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Distinguish missing delivery, disputed delivery and duplicate acceptance by original request links. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep internal service reconciliation status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped reconciliation source references
   ↓
Qualify internal service reconciliation in departmental reconciliation
   ↓
Authorized departmental reconciliation reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete internal service reconciliation evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier internal service reconciliation evidence untouched; never promote to a pass.

# Serialization

Versioned boundary fields: `source_ref`, `owner_ref`, `expected_revision`, `discrepancy_kind`, `observed_at`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-G, prove exactly the internal service reconciliation input and qualification status. **Durable recovery and migration (NotRun).** Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot.
