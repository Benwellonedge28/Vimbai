<!-- Partnership valuation basis evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns valuation evidence administrative evidence status, stable source links and retained decisions in partnerships revaluation / execution.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For valuation evidence, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped revaluation / execution source references
   ↓
Partnership valuation basis evidence only
   ↓
Authorized partnerships revaluation / execution reviewer
~~~

# Scalability

Page by the stable valuation evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original Rev176 §P04 is the governing scenario. New module-specific negative case (proposed): A synthetic draft cites condition-based valuation edition V1 and USD 500 at the June cut. V2 coincidentally gives USD 500 using a different basis at the July cut. Do not mark V2 corroboration of V1, change the approved historical worksheet, or imply a title change.
