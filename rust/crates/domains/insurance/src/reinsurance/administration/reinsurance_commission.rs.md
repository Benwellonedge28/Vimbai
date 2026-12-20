<!-- Qualify reinsurance commission in insurance reinsurance / administration; planned design only, no implementation claimed. -->

# Ownership

This file owns reinsurance commission administrative evidence status, stable source links and retained decisions in insurance reinsurance / administration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. For reinsurance commission, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped reinsurance / administration source references
   ↓
Qualify reinsurance commission in insurance reinsurance / administration
   ↓
Authorized insurance reinsurance / administration reviewer
~~~

# Scalability

Page by the stable reinsurance commission identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reinsurance commission readback state unchanged. Never infer a pass.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I05, verify the exact reinsurance commission evidence and independent status. Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt.
