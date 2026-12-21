<!-- Qualify interrupted restriction release in npo recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted restriction release administrative evidence status, stable source links and retained decisions in npo recovery.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. For interrupted restriction release, qualify under the exact policy edition and purpose before admitting an allocation, priority or spending decision. Persist eligibility separately from any verified effect. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recovery source references
   ↓
Qualify interrupted restriction release in npo recovery
   ↓
Authorized npo recovery reviewer
~~~

# Scalability

Page by the stable interrupted restriction release identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior interrupted restriction release readback state unchanged. Never infer a pass.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N07, verify the exact interrupted restriction release evidence and independent status. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports.
