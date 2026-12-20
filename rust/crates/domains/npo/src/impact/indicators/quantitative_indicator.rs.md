<!-- Qualify quantitative indicator in npo impact / indicators; planned design only, no implementation claimed. -->

# Ownership

This file owns quantitative indicator administrative evidence status, stable source links and retained decisions in npo impact / indicators.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. For quantitative indicator, pin the impact / indicators record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped impact / indicators source references
   ↓
Qualify quantitative indicator in npo impact / indicators
   ↓
Authorized npo impact / indicators reviewer
~~~

# Scalability

Page by the stable quantitative indicator identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior quantitative indicator readback state unchanged. Never infer a pass.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N05, verify the exact quantitative indicator evidence and independent status. With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance.
