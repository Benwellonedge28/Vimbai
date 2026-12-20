<!-- Qualify ownership change report in partnerships reporting / changes; planned design only, no implementation claimed. -->

# Ownership

This file owns ownership change report administrative evidence status, stable source links and retained decisions in partnerships reporting / changes.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Release requires current access and approved edition; suspicion is an observation, not proof. Sign-off, publication, recipient delivery and legal compliance do not imply one another. For ownership change report, require current scoped access plus source, edition and cutoff. Redact unnecessary protected fields before output; lack of evidence cannot count as a clean result. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped reporting / changes source references
   ↓
Qualify ownership change report in partnerships reporting / changes
   ↓
Authorized partnerships reporting / changes reviewer
~~~

# Scalability

Page by the stable ownership change report identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior ownership change report readback state unchanged. Never infer a pass.

# Serialization

Version `report_revision`, `scope`, `case_evidence_ref`, `approval_ref`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P07, verify the exact ownership change report evidence and independent status. Revoke a recipient after dissolution report generation but before issue. The report is not delivered or exposed by search, and the evidence chain records the denied release.
