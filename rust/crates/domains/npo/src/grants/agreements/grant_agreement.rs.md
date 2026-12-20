<!-- Grant agreement scope evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns grant agreement administrative evidence status, stable source links and retained decisions in npo grants / agreements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. For grant agreement, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / agreements source references
   ↓
Grant agreement scope evidence only
   ↓
Authorized npo grants / agreements reviewer
~~~

# Scalability

Page by the stable grant agreement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original Rev176 §N02 is the governing scenario. New module-specific negative case (proposed): A synthetic restricted grant and a designated internal fund both show USD 100 and the label Reading. Agreement A binds the restricted grant to programme P1; a receipt references the designated fund in P2. It cannot corroborate the A/P1 application, which stays unverified with USD 100 unresolved. No fund state changes.
