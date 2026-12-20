<!-- Qualify reporting obligation in npo compliance; planned design only, no implementation claimed. -->

# Ownership

This file owns reporting obligation administrative evidence status, stable source links and retained decisions in npo compliance.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. For reporting obligation, require current scoped access plus source, edition and cutoff. Redact unnecessary protected fields before output; lack of evidence cannot count as a clean result. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped compliance source references
   ↓
Qualify reporting obligation in npo compliance
   ↓
Authorized npo compliance reviewer
~~~

# Scalability

Page by the stable reporting obligation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reporting obligation readback state unchanged. Never infer a pass.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N05, verify the exact reporting obligation evidence and independent status. With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance.
