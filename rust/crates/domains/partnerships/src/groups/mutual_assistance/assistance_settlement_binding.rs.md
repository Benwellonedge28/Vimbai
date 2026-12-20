<!-- Qualify assistance settlement binding in partnerships groups / mutual assistance; planned design only, no implementation claimed. -->

# Ownership

This file owns assistance settlement binding administrative evidence status, stable source links and retained decisions in partnerships groups / mutual assistance.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Voting, schedule, pool contribution and actual payout remain separate. Only eligible, confirmed contributions affect available pool; no transfer execution by Partnerships. For assistance settlement binding, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped groups / mutual assistance source references
   ↓
Qualify assistance settlement binding in partnerships groups / mutual assistance
   ↓
Authorized partnerships groups / mutual assistance reviewer
~~~

# Scalability

Page by the stable assistance settlement binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior assistance settlement binding readback state unchanged. Never infer a pass.

# Serialization

Version `pool_id`, `cycle_id`, `participant_scope`, `payout_revision`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P06, verify the exact assistance settlement binding evidence and independent status. Three participants pledge USD20 each but only two contributions are verified. Pool shows USD40 confirmed and USD20 outstanding; proposed USD60 payout is blocked.
