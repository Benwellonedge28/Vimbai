<!-- Qualify inflation adjusted projection in pensions projections; planned design only, no implementation claimed. -->

# Ownership

This file owns inflation adjusted projection administrative evidence status, stable source links and retained decisions in pensions projections.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For inflation adjusted projection, pin the basis, model edition, exact input units, cutoff and observed-versus-assumed status. Revaluation appends a new result, never overwrites a prior qualified snapshot. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped projections source references
   ↓
Qualify inflation adjusted projection in pensions projections
   ↓
Authorized pensions projections reviewer
~~~

# Scalability

Page by the stable inflation adjusted projection identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior inflation adjusted projection readback state unchanged. Never infer a pass.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P04, verify the exact inflation adjusted projection evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
