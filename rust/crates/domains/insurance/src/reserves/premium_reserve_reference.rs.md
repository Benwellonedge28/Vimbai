<!-- Qualify premium reserve reference in insurance reserves; planned design only, no implementation claimed. -->

# Ownership

This file owns premium reserve reference administrative evidence status, stable source links and retained decisions in insurance reserves.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. For premium reserve reference, pin the basis, model edition, exact input units, cutoff and observed-versus-assumed status. Revaluation appends a new result, never overwrites a prior qualified snapshot. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped reserves source references
   ↓
Qualify premium reserve reference in insurance reserves
   ↓
Authorized insurance reserves reviewer
~~~

# Scalability

Page by the stable premium reserve reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior premium reserve reference readback state unchanged. Never infer a pass.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I06, verify the exact premium reserve reference evidence and independent status. Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically.
