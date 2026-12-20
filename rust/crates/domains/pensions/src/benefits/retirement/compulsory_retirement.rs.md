<!-- Qualify compulsory retirement in pensions benefits / retirement; planned design only, no implementation claimed. -->

# Ownership

This file owns compulsory retirement administrative evidence status, stable source links and retained decisions in pensions benefits / retirement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. For compulsory retirement, pin the benefits / retirement record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped benefits / retirement source references
   ↓
Qualify compulsory retirement in pensions benefits / retirement
   ↓
Authorized pensions benefits / retirement reviewer
~~~

# Scalability

Page by the stable compulsory retirement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior compulsory retirement readback state unchanged. Never infer a pass.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P03, verify the exact compulsory retirement evidence and independent status. A transfer of USD500 is approved and the receiving scheme acknowledges a request only; neither final acceptance nor settlement may be recorded.
