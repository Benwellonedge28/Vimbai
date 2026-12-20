<!-- Qualify application budget binding in npo grants / applications; planned design only, no implementation claimed. -->

# Ownership

This file owns application budget binding administrative evidence status, stable source links and retained decisions in npo grants / applications.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. For application budget binding, pin the grants / applications record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / applications source references
   ↓
Qualify application budget binding in npo grants / applications
   ↓
Authorized npo grants / applications reviewer
~~~

# Scalability

Page by the stable application budget binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior application budget binding readback state unchanged. Never infer a pass.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N02, verify the exact application budget binding evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
