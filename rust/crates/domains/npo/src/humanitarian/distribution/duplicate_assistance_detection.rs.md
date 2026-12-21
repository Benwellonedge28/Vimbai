<!-- Qualify duplicate assistance detection in npo humanitarian / distribution; planned design only, no implementation claimed. -->

# Ownership

This file owns duplicate assistance detection administrative evidence status, stable source links and retained decisions in npo humanitarian / distribution.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Eligibility, planned participation and verified delivery are distinct. Never expose beneficiary or volunteer identity in public programme outputs by default. For duplicate assistance detection, pin the humanitarian / distribution record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped humanitarian / distribution source references
   ↓
Qualify duplicate assistance detection in npo humanitarian / distribution
   ↓
Authorized npo humanitarian / distribution reviewer
~~~

# Scalability

Page by the stable duplicate assistance detection identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior duplicate assistance detection readback state unchanged. Never infer a pass.

# Serialization

Version `programme_revision`, `participant_ref`, `consent_scope`, `service_record_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N04, verify the exact duplicate assistance detection evidence and independent status. A plan targets 100 people, 70 registered and 50 verified deliveries. Report three separate counts; a later revocation blocks identity export without erasing authorized aggregate history.
