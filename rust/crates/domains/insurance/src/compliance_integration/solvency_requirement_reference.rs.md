<!-- Qualify solvency requirement reference in insurance compliance integration; planned design only, no implementation claimed. -->

# Ownership

This file owns solvency requirement reference administrative evidence status, stable source links and retained decisions in insurance compliance integration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Independently qualify disclosure, recognition, posting and delivery; prohibit inferred authorization or fabricated compliance status. For solvency requirement reference, pin the compliance integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped compliance integration source references
   ↓
Qualify solvency requirement reference in insurance compliance integration
   ↓
Authorized insurance compliance integration reviewer
~~~

# Scalability

Page by the stable solvency requirement reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior solvency requirement reference readback state unchanged. Never infer a pass.

# Serialization

Version `report_edition`, `disclosure_scope`, `approval_ref`, `recognition_candidate_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I07, verify the exact solvency requirement reference evidence and independent status. A report is assembled but approval is withheld: it cannot be published or transmitted; a report totals snapshot cannot prove a Ledger Services receipt.
