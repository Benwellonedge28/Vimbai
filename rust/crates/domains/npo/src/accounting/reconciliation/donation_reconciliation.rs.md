<!-- Qualify donation reconciliation in npo accounting / reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns donation reconciliation administrative evidence status, stable source links and retained decisions in npo accounting / reconciliation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A donation receipt is not a posting receipt; Accounting judges financial meaning and Ledger Services confirms commits. Keep allocations traceable by purpose without duplicate debit or credit. For donation reconciliation, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped accounting / reconciliation source references
   ↓
Qualify donation reconciliation in npo accounting / reconciliation
   ↓
Authorized npo accounting / reconciliation reviewer
~~~

# Scalability

Page by the stable donation reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior donation reconciliation readback state unchanged. Never infer a pass.

# Serialization

Version `fund_id`, `economic_event_ref`, `source_evidence_ref`, `recognition_ref`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N06, verify the exact donation reconciliation evidence and independent status. Receipt USD30 and recognition pending do not increase posted ledgers; after a lost posting reply verify original operation before any retry and show exactly one confirmed result.
