<!-- Qualify hierarchy node in departmental hierarchy; planned design only, no implementation claimed. -->

# Ownership

This file owns hierarchy node administrative evidence status, stable source links and retained decisions in departmental hierarchy.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require canonical department pointer and active status at applicable cut. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped hierarchy source references
   ↓
Qualify hierarchy node in departmental hierarchy
   ↓
Authorized departmental hierarchy reviewer
~~~

# Scalability

Page by the stable hierarchy node identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior hierarchy node readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-07: Reparent department under one of its descendants. Expected: Reject cycle with no mutation, preserving earlier hierarchy and historical reports. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 D136-F, verify the exact hierarchy node evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
