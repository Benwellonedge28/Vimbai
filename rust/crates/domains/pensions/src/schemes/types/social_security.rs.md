<!-- Qualify social security in pensions schemes / types; planned design only, no implementation claimed. -->

# Ownership

This file owns social security administrative evidence status, stable source links and retained decisions in pensions schemes / types.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For social security, pin the schemes / types record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped schemes / types source references
   ↓
Qualify social security in pensions schemes / types
   ↓
Authorized pensions schemes / types reviewer
~~~

# Scalability

Page by the stable social security identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior social security readback state unchanged. Never infer a pass.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P01, verify the exact social security evidence and independent status. An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration.
