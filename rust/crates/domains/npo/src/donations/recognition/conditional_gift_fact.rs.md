<!-- Qualify conditional gift fact in npo donations / recognition; planned design only, no implementation claimed. -->

# Ownership

This file owns conditional gift fact administrative evidence status, stable source links and retained decisions in npo donations / recognition.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. For conditional gift fact, qualify under the exact policy edition and purpose before admitting an allocation, priority or spending decision. Persist eligibility separately from any verified effect. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped donations / recognition source references
   ↓
Qualify conditional gift fact in npo donations / recognition
   ↓
Authorized npo donations / recognition reviewer
~~~

# Scalability

Page by the stable conditional gift fact identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior conditional gift fact readback state unchanged. Never infer a pass.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N03, verify the exact conditional gift fact evidence and independent status. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.
