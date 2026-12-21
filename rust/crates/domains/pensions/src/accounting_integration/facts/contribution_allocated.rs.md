<!-- Qualify contribution allocated in pensions accounting integration / facts; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution allocated administrative evidence status, stable source links and retained decisions in pensions accounting integration / facts.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. For contribution allocated, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped accounting integration / facts source references
   ↓
Qualify contribution allocated in pensions accounting integration / facts
   ↓
Authorized pensions accounting integration / facts reviewer
~~~

# Scalability

Page by the stable contribution allocated identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contribution allocated readback state unchanged. Never infer a pass.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P06, verify the exact contribution allocated evidence and independent status. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled.
