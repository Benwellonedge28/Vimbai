<!-- Qualify participation interest in partnerships joint ventures / participants; planned design only, no implementation claimed. -->

# Ownership

This file owns participation interest administrative evidence status, stable source links and retained decisions in partnerships joint ventures / participants.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Voting, schedule, pool contribution and actual payout remain separate. Only eligible, confirmed contributions affect available pool; no transfer execution by Partnerships. For participation interest, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped joint ventures / participants source references
   ↓
Qualify participation interest in partnerships joint ventures / participants
   ↓
Authorized partnerships joint ventures / participants reviewer
~~~

# Scalability

Page by the stable participation interest identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior participation interest readback state unchanged. Never infer a pass.

# Serialization

Version `pool_id`, `cycle_id`, `participant_scope`, `payout_revision`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P06, verify the exact participation interest evidence and independent status. Three participants pledge USD20 each but only two contributions are verified. Pool shows USD40 confirmed and USD20 outstanding; proposed USD60 payout is blocked.
