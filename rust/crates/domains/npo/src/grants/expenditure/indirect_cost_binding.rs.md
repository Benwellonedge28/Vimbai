<!-- Grant indirect-cost basis evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns indirect cost binding administrative evidence status, stable source links and retained decisions in npo grants / expenditure.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. For indirect cost binding, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / expenditure source references
   ↓
Grant indirect-cost basis evidence
   ↓
Authorized npo grants / expenditure reviewer
~~~

# Scalability

Page by the stable indirect cost binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original Rev176 §N02 is the governing scenario. New module-specific negative case (proposed): For fictional grant G1, basis edition E1 includes USD 80 eligible direct costs and USD 20 excluded costs. Offer a USD 100 denominator calculated from both classes but labeled as the same edition. Return BasisMismatch and leave the indirect-cost result unresolved; do not infer eligibility or change the grant balance.
