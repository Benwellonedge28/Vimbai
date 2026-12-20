<!-- Qualify beneficiary allocation in insurance benefits; planned design only, no implementation claimed. -->

# Ownership

This file owns beneficiary allocation administrative evidence status, stable source links and retained decisions in insurance benefits.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For beneficiary allocation, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped benefits source references
   ↓
Qualify beneficiary allocation in insurance benefits
   ↓
Authorized insurance benefits reviewer
~~~

# Scalability

Page by the stable beneficiary allocation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior beneficiary allocation readback state unchanged. Never infer a pass.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I03, verify the exact beneficiary allocation evidence and independent status. Approve USD80 after adjudicating USD100; USD0 is verified received until evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.
