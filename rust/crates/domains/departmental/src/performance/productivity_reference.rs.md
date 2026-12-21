<!-- Qualify productivity reference in departmental performance; planned design only, no implementation claimed. -->

# Ownership

This file owns productivity reference administrative evidence, qualification and original identity links in departmental performance.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Require matched accepted output and eligible labour/resource input; no unweighted cross-unit average. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep productivity reference status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped performance source references
   ↓
Qualify productivity reference in departmental performance
   ↓
Authorized departmental performance reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete productivity reference evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier productivity reference evidence untouched; never promote to a pass.

# Serialization

Versioned boundary fields: `definition_revision`, `period`, `value`, `unit`, `coverage`, `source_refs`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-E, prove exactly the productivity reference input and qualification status. **Financial attribution and shared performance (NotRun).** Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states.
