<!-- Qualify replacement cost reference in insurance property; planned design only, no implementation claimed. -->

# Ownership

This file owns replacement cost reference administrative evidence status, stable source links and retained decisions in insurance property.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. For replacement cost reference, pin the property record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped property source references
   ↓
Qualify replacement cost reference in insurance property
   ↓
Authorized insurance property reviewer
~~~

# Scalability

Page by the stable replacement cost reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior replacement cost reference readback state unchanged. Never infer a pass.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I04, verify the exact replacement cost reference evidence and independent status. Two conflicting observations straddle the bound parametric threshold. Preserve both and create no payable until the designated evidence owner resolves them.
