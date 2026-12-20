<!-- Qualify local beneficiary registration in npo offline; planned design only, no implementation claimed. -->

# Ownership

This file owns local beneficiary registration administrative evidence status, stable source links and retained decisions in npo offline.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. For local beneficiary registration, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped offline source references
   ↓
Qualify local beneficiary registration in npo offline
   ↓
Authorized npo offline reviewer
~~~

# Scalability

Page by the stable local beneficiary registration identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior local beneficiary registration readback state unchanged. Never infer a pass.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N07, verify the exact local beneficiary registration evidence and independent status. Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports.
