<!-- Qualify reporting schedule in npo grants / reporting; planned design only, no implementation claimed. -->

# Ownership

This file owns reporting schedule administrative evidence status, stable source links and retained decisions in npo grants / reporting.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. For reporting schedule, require current scoped access plus source, edition and cutoff. Redact unnecessary protected fields before output; lack of evidence cannot count as a clean result. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / reporting source references
   ↓
Qualify reporting schedule in npo grants / reporting
   ↓
Authorized npo grants / reporting reviewer
~~~

# Scalability

Page by the stable reporting schedule identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reporting schedule readback state unchanged. Never infer a pass.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N02, verify the exact reporting schedule evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
