<!-- Qualify validation report in pensions validation; planned design only, no implementation claimed. -->

# Ownership

This file owns validation report administrative evidence status, stable source links and retained decisions in pensions validation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For validation report, require current scoped access and report the evidence edition and cutoff; redact protected contents before export and keep not-run distinct from empty. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped validation source references
   ↓
Qualify validation report in pensions validation
   ↓
Authorized pensions validation reviewer
~~~

# Scalability

Page by the stable validation report identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior validation report readback state unchanged. Never infer a pass.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P07, verify the exact validation report evidence and independent status. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence.
