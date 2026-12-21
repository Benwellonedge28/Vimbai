<!-- Qualify contribution conflict in pensions synchronisation; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution conflict administrative evidence status, stable source links and retained decisions in pensions synchronisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. For contribution conflict, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped synchronisation source references
   ↓
Qualify contribution conflict in pensions synchronisation
   ↓
Authorized pensions synchronisation reviewer
~~~

# Scalability

Page by the stable contribution conflict identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contribution conflict readback state unchanged. Never infer a pass.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P08, verify the exact contribution conflict evidence and independent status. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
