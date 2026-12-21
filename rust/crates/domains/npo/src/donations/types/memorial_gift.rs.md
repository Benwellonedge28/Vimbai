<!-- Qualify memorial gift in npo donations / types; planned design only, no implementation claimed. -->

# Ownership

This file owns memorial gift administrative evidence status, stable source links and retained decisions in npo donations / types.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. For memorial gift, pin the donations / types record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped donations / types source references
   ↓
Qualify memorial gift in npo donations / types
   ↓
Authorized npo donations / types reviewer
~~~

# Scalability

Page by the stable memorial gift identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior memorial gift readback state unchanged. Never infer a pass.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N03, verify the exact memorial gift evidence and independent status. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.
