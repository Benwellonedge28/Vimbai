<!-- Qualify authenticity evidence in npo receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns authenticity evidence administrative evidence status, stable source links and retained decisions in npo receipts.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. For authenticity evidence, require current scoped access plus source, edition and cutoff. Redact unnecessary protected fields before output; lack of evidence cannot count as a clean result. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped receipts source references
   ↓
Qualify authenticity evidence in npo receipts
   ↓
Authorized npo receipts reviewer
~~~

# Scalability

Page by the stable authenticity evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior authenticity evidence readback state unchanged. Never infer a pass.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N03, verify the exact authenticity evidence evidence and independent status. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.
