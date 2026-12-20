<!-- Qualify restriction release in npo endowments / lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns restriction release administrative evidence status, stable source links and retained decisions in npo endowments / lifecycle.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. Require a release instrument tied to the exact original restriction, purpose, amount and scope. Partial release cannot spend or relax the remainder. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped endowments / lifecycle source references
   ↓
Qualify restriction release in npo endowments / lifecycle
   ↓
Authorized npo endowments / lifecycle reviewer
~~~

# Scalability

Page by the stable restriction release identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior restriction release readback state unchanged. Never infer a pass.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N02, verify the exact restriction release evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
