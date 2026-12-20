<!-- Qualify commission agreement reference in insurance commissions; planned design only, no implementation claimed. -->

# Ownership

This file owns commission agreement reference administrative evidence status, stable source links and retained decisions in insurance commissions.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A quote or premium assessment is not binding coverage or observed receipt; pin the incident-effective policy edition. For commission agreement reference, pin the commissions record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped commissions source references
   ↓
Qualify commission agreement reference in insurance commissions
   ↓
Authorized insurance commissions reviewer
~~~

# Scalability

Page by the stable commission agreement reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior commission agreement reference readback state unchanged. Never infer a pass.

# Serialization

Version `policy_revision`, `coverage_window`, `quote_ref`, `limit_kind`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I02, verify the exact commission agreement reference evidence and independent status. A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision.
