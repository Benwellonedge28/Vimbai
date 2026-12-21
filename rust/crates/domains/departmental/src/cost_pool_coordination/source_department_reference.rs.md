<!-- Qualify source department reference in departmental cost pool coordination; planned design only, no implementation claimed. -->

# Ownership

This file owns source department reference administrative evidence status, stable source links and retained decisions in departmental cost pool coordination.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Verify canonical scoped source department and historical cut. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped cost pool coordination source references
   ↓
Qualify source department reference in departmental cost pool coordination
   ↓
Authorized departmental cost pool coordination reviewer
~~~

# Scalability

Page by the stable source department reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior source department reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-08: Rename a department while allocating prior-period costs. Expected: Keep canonical ID and prior history; current name must not alter prior financial evidence. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 D136-F, verify the exact source department reference evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
