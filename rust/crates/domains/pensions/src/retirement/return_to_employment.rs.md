<!-- Qualify return to employment in pensions retirement; planned design only, no implementation claimed. -->

# Ownership

This file owns return to employment administrative evidence status, stable source links and retained decisions in pensions retirement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. For return to employment, pin the basis, model edition, exact input units, cutoff and observed-versus-assumed status. Revaluation appends a new result, never overwrites a prior qualified snapshot. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped retirement source references
   ↓
Qualify return to employment in pensions retirement
   ↓
Authorized pensions retirement reviewer
~~~

# Scalability

Page by the stable return to employment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior return to employment readback state unchanged. Never infer a pass.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P03, verify the exact return to employment evidence and independent status. A transfer of USD500 is approved and the receiving scheme acknowledges a request only; neither final acceptance nor settlement may be recorded.
