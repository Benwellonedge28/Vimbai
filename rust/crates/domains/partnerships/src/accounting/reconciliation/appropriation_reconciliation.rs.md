<!-- Qualify appropriation reconciliation in partnerships accounting / reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns appropriation reconciliation administrative evidence status, stable source links and retained decisions in partnerships accounting / reconciliation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. For appropriation reconciliation, pin the accounting / reconciliation record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped accounting / reconciliation source references
   ↓
Qualify appropriation reconciliation in partnerships accounting / reconciliation
   ↓
Authorized partnerships accounting / reconciliation reviewer
~~~

# Scalability

Page by the stable appropriation reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior appropriation reconciliation readback state unchanged. Never infer a pass.

# Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P03, verify the exact appropriation reconciliation evidence and independent status. Allocate USD100.01 at equal approved ratios using recorded cent-residual rule: totals equal USD100.01; changing the partner sort order cannot change recipient of the cent.
