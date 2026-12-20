<!-- Qualify expenditure variance reference in departmental metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns expenditure variance reference administrative evidence status, stable source links and retained decisions in departmental metrics.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Use approved sign convention and scope; don't silently reinterpret legacy budget-minus-revenue. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped metrics source references
   ↓
Qualify expenditure variance reference in departmental metrics
   ↓
Authorized departmental metrics reviewer
~~~

# Scalability

Page by the stable expenditure variance reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior expenditure variance reference readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `metric_ref`, `definition_revision`, `window`, `numerator_ref`, `denominator_ref`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-C, verify the exact expenditure variance reference evidence and independent status. **Causal delivery and qualified projections (NotRun).** At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score.
