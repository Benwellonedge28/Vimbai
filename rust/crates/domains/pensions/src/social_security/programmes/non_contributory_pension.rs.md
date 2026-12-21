<!-- Qualify non contributory pension in pensions social security / programmes; planned design only, no implementation claimed. -->

# Ownership

This file owns non contributory pension administrative evidence status, stable source links and retained decisions in pensions social security / programmes.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For non contributory pension, pin the social security / programmes record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped social security / programmes source references
   ↓
Qualify non contributory pension in pensions social security / programmes
   ↓
Authorized pensions social security / programmes reviewer
~~~

# Scalability

Page by the stable non contributory pension identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior non contributory pension readback state unchanged. Never infer a pass.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P05, verify the exact non contributory pension evidence and independent status. Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination.
