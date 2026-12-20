<!-- Qualify custody assignment in departmental integration / assets; planned design only, no implementation claimed. -->

# Ownership

This file owns custody assignment administrative evidence status, stable source links and retained decisions in departmental integration / assets.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Send approved association request; require Asset owner decision before qualifying custody. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / assets source references
   ↓
Qualify custody assignment in departmental integration / assets
   ↓
Authorized departmental integration / assets reviewer
~~~

# Scalability

Page by the stable custody assignment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior custody assignment readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `asset_ref`, `custody_ref`, `window`, `owner_revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-G, verify the exact custody assignment evidence and independent status. **Owner boundaries (NotRun).** For a fulfilled internal service of 6 accepted units at USD2.50, produce eligible draft USD15.00 only. Accounting approval plus a draft journal is not posting. Approved stock request, dispatch, physical acceptance, Costing aggregation and financial commitment each require their own evidence. Supplying correct numbers from a different Book cannot qualify.
