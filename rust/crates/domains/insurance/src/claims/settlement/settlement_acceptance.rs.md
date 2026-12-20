<!-- Qualify settlement acceptance in insurance claims / settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns settlement acceptance administrative evidence status, stable source links and retained decisions in insurance claims / settlement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For settlement acceptance, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped claims / settlement source references
   ↓
Qualify settlement acceptance in insurance claims / settlement
   ↓
Authorized insurance claims / settlement reviewer
~~~

# Scalability

Page by the stable settlement acceptance identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior settlement acceptance readback state unchanged. Never infer a pass.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I03, verify the exact settlement acceptance evidence and independent status. Approve USD80 after adjudicating USD100; USD0 is verified received until evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.
