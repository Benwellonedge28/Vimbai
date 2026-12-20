<!-- Qualify reconciliation in departmental integration / payroll; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation administrative evidence status, stable source links and retained decisions in departmental integration / payroll.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Compare accepted workforce basis and approved payroll costs by scope and version without rewriting payroll. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / payroll source references
   ↓
Qualify reconciliation in departmental integration / payroll
   ↓
Authorized departmental integration / payroll reviewer
~~~

# Scalability

Page by the stable reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reconciliation readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `person_ref`, `run_ref`, `period`, `scope`, `classified_amount`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-G, verify the exact reconciliation evidence and independent status. **Owner boundaries (NotRun).** For a fulfilled internal service of 6 accepted units at USD2.50, produce eligible draft USD15.00 only. Accounting approval plus a draft journal is not posting. Approved stock request, dispatch, physical acceptance, Costing aggregation and financial commitment each require their own evidence. Supplying correct numbers from a different Book cannot qualify.
