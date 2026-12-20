<!-- Qualify existing partner allocation in partnerships revaluation / allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns existing partner allocation administrative evidence status, stable source links and retained decisions in partnerships revaluation / allocation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For existing partner allocation, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped revaluation / allocation source references
   ↓
Qualify existing partner allocation in partnerships revaluation / allocation
   ↓
Authorized partnerships revaluation / allocation reviewer
~~~

# Scalability

Page by the stable existing partner allocation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior existing partner allocation readback state unchanged. Never infer a pass.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P04, verify the exact existing partner allocation evidence and independent status. A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending.
