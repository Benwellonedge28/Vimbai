<!-- Audit statement reporting entity reference; planned design only, no implementation claimed. -->

# Ownership

This file owns financial statement reference administrative evidence status, stable source links and retained decisions in audit financial audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Financial statement reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped financial audit source references
   ↓
Audit statement reporting entity reference
   ↓
Authorized audit financial audit reviewer
~~~

# Scalability

Page by the stable financial statement reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Original Rev176 §Q is the governing scenario. New module-specific negative case (proposed): A synthetic statement appendix totals USD 420 for reporting entity E1. Supply a same-period appendix with the same total from consolidated entity G1. Report EntityScopeMismatch; keep the E1 statement reference unchanged and do not mark its assertion verified.
