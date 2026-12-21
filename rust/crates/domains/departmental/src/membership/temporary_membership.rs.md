<!-- Qualify temporary membership in departmental membership; planned design only, no implementation claimed. -->

# Ownership

This file owns temporary membership administrative evidence status, stable source links and retained decisions in departmental membership.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Apply verified interval without making old role remain accessible by default. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped membership source references
   ↓
Qualify temporary membership in departmental membership
   ↓
Authorized departmental membership reviewer
~~~

# Scalability

Page by the stable temporary membership identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior temporary membership readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-06: Worker splits one approved workload 60/40 across two departments. Expected: Exact authorized assignment shares conserve one workload and do not duplicate hours. HD84-13 (NotRun): Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. At Rev176 D136-F, verify the exact temporary membership evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
