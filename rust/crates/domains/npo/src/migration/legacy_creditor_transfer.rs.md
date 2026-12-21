<!-- Qualify legacy creditor transfer in npo migration; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy creditor transfer administrative evidence status, stable source links and retained decisions in npo migration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. For legacy creditor transfer, use the scoped stable reference and effective relationship interval; shared name or membership does not grant power or prove a balance. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped migration source references
   ↓
Qualify legacy creditor transfer in npo migration
   ↓
Authorized npo migration reviewer
~~~

# Scalability

Page by the stable legacy creditor transfer identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior legacy creditor transfer readback state unchanged. Never infer a pass.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N07, verify the exact legacy creditor transfer evidence and independent status. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports.
