<!-- Qualify contingent beneficiary in pensions beneficiaries; planned design only, no implementation claimed. -->

# Ownership

This file owns contingent beneficiary administrative evidence status, stable source links and retained decisions in pensions beneficiaries.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For contingent beneficiary, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped beneficiaries source references
   ↓
Qualify contingent beneficiary in pensions beneficiaries
   ↓
Authorized pensions beneficiaries reviewer
~~~

# Scalability

Page by the stable contingent beneficiary identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contingent beneficiary readback state unchanged. Never infer a pass.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P01, verify the exact contingent beneficiary evidence and independent status. An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration.
