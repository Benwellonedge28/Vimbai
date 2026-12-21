<!-- Qualify membership termination in departmental membership; planned design only, no implementation claimed. -->

# Ownership

This file owns membership termination administrative evidence status, stable source links and retained decisions in departmental membership.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Preserve employment and access owner scopes separately and close only named membership. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped membership source references
   ↓
Qualify membership termination in departmental membership
   ↓
Authorized departmental membership reviewer
~~~

# Scalability

Page by the stable membership termination identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior membership termination readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-13: Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. HD84-16 (NotRun): Merge two departments with overlapping membership, live budget commitments and unchanged historical reports. Expected: Preserve predecessor IDs, recheck overlapping scope and budget ownership, and activate only witnessed successor mappings. At Rev176 D136-F, verify the exact membership termination evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
