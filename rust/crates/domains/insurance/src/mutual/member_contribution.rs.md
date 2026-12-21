<!-- Qualify member contribution in insurance mutual; planned design only, no implementation claimed. -->

# Ownership

This file owns member contribution administrative evidence status, stable source links and retained decisions in insurance mutual.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. For member contribution, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped mutual source references
   ↓
Qualify member contribution in insurance mutual
   ↓
Authorized insurance mutual reviewer
~~~

# Scalability

Page by the stable member contribution identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior member contribution readback state unchanged. Never infer a pass.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I05, verify the exact member contribution evidence and independent status. Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt.
