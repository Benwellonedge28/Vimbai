<!-- Qualify budget transfer reference in departmental restructuring / transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns budget transfer reference administrative evidence status, stable source links and retained decisions in departmental restructuring / transfer.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require Budgeting owner receipt for true budget effect; authority cannot follow personnel by inference. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restructuring / transfer source references
   ↓
Qualify budget transfer reference in departmental restructuring / transfer
   ↓
Authorized departmental restructuring / transfer reviewer
~~~

# Scalability

Page by the stable budget transfer reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior budget transfer reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-12: Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. HD84-16 (NotRun): Merge two departments with overlapping membership, live budget commitments and unchanged historical reports. Expected: Preserve predecessor IDs, recheck overlapping scope and budget ownership, and activate only witnessed successor mappings. At Rev176 D136-F, verify the exact budget transfer reference evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
