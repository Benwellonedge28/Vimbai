<!-- Qualify partner current entitlement in partnerships dissolution / distribution; planned design only, no implementation claimed. -->

# Ownership

This file owns partner current entitlement administrative evidence status, stable source links and retained decisions in partnerships dissolution / distribution.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. An obligation, priority determination, payment proposal, confirmed payment and waiver are distinct; no residual distribution before outstanding creditors are resolved or independently reserved under approved terms. For partner current entitlement, use the scoped stable reference and effective relationship interval; shared name or membership does not grant power or prove a balance. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped dissolution / distribution source references
   ↓
Qualify partner current entitlement in partnerships dissolution / distribution
   ↓
Authorized partnerships dissolution / distribution reviewer
~~~

# Scalability

Page by the stable partner current entitlement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior partner current entitlement readback state unchanged. Never infer a pass.

# Serialization

Version `creditor_id`, `claim_priority`, `obligation_ref`, `verified_settlement_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P05, verify the exact partner current entitlement evidence and independent status. USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction.
