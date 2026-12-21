<!-- Qualify retrocession contract reference in insurance reinsurance / retrocession; planned design only, no implementation claimed. -->

# Ownership

This file owns retrocession contract reference administrative evidence status, stable source links and retained decisions in insurance reinsurance / retrocession.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. For retrocession contract reference, pin the reinsurance / retrocession record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped reinsurance / retrocession source references
   ↓
Qualify retrocession contract reference in insurance reinsurance / retrocession
   ↓
Authorized insurance reinsurance / retrocession reviewer
~~~

# Scalability

Page by the stable retrocession contract reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior retrocession contract reference readback state unchanged. Never infer a pass.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I05, verify the exact retrocession contract reference evidence and independent status. Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt.
