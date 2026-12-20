<!-- Qualify compliance evidence in pensions compliance; planned design only, no implementation claimed. -->

# Ownership

This file owns compliance evidence administrative evidence status, stable source links and retained decisions in pensions compliance.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. For compliance evidence, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped compliance source references
   ↓
Qualify compliance evidence in pensions compliance
   ↓
Authorized pensions compliance reviewer
~~~

# Scalability

Page by the stable compliance evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior compliance evidence readback state unchanged. Never infer a pass.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P05, verify the exact compliance evidence evidence and independent status. Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination.
