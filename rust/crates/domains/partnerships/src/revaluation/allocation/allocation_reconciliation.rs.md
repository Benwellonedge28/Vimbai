<!-- Partnership revaluation allocation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation reconciliation administrative evidence status, stable source links and retained decisions in partnerships revaluation / allocation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For allocation reconciliation, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped revaluation / allocation source references
   ↓
Partnership revaluation allocation evidence
   ↓
Authorized partnerships revaluation / allocation reviewer
~~~

# Scalability

Page by the stable allocation reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original Rev176 §P04 is the governing scenario. New module-specific negative case (proposed): A two-line synthetic worksheet reconciles USD 90 total using USD 60 and USD 30 keyed to rows R1 and R2. The comparison worksheet relinks USD 30 to revision R2-old while the total remains USD 90. Flag the row-level lineage discrepancy and retain the approved as-of worksheet; do not update partner balances or rights.
