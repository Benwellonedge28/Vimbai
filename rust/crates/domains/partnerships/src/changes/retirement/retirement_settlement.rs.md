<!-- Qualify retirement settlement in partnerships changes / retirement; planned design only, no implementation claimed. -->

# Ownership

This file owns retirement settlement administrative evidence status, stable source links and retained decisions in partnerships changes / retirement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For retirement settlement, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped changes / retirement source references
   ↓
Qualify retirement settlement in partnerships changes / retirement
   ↓
Authorized partnerships changes / retirement reviewer
~~~

# Scalability

Page by the stable retirement settlement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior retirement settlement readback state unchanged. Never infer a pass.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P04, verify the exact retirement settlement evidence and independent status. A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending.
