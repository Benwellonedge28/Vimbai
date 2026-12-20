<!-- Qualify allocation basis binding in npo functional expenses; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation basis binding administrative evidence status, stable source links and retained decisions in npo functional expenses.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. For allocation basis binding, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped functional expenses source references
   ↓
Qualify allocation basis binding in npo functional expenses
   ↓
Authorized npo functional expenses reviewer
~~~

# Scalability

Page by the stable allocation basis binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior allocation basis binding readback state unchanged. Never infer a pass.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N02, verify the exact allocation basis binding evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
