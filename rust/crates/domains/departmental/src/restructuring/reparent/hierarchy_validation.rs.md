<!-- Qualify hierarchy validation in departmental restructuring / reparent; planned design only, no implementation claimed. -->

# Ownership

This file owns hierarchy validation administrative evidence status, stable source links and retained decisions in departmental restructuring / reparent.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Prove valid parent and acyclic scoped hierarchy before changing state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restructuring / reparent source references
   ↓
Qualify hierarchy validation in departmental restructuring / reparent
   ↓
Authorized departmental restructuring / reparent reviewer
~~~

# Scalability

Page by the stable hierarchy validation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior hierarchy validation readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-07: Reparent department under one of its descendants. Expected: Reject cycle with no mutation, preserving earlier hierarchy and historical reports. HD84-16 (NotRun): Merge two departments with overlapping membership, live budget commitments and unchanged historical reports. Expected: Preserve predecessor IDs, recheck overlapping scope and budget ownership, and activate only witnessed successor mappings. At Rev176 D136-F, verify the exact hierarchy validation evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
