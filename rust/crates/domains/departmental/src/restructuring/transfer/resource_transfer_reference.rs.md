<!-- Qualify resource transfer reference in departmental restructuring / transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns resource transfer reference administrative evidence status, stable source links and retained decisions in departmental restructuring / transfer.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Link independently authorized transfer and assets/work request; no direct movement or title change. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restructuring / transfer source references
   ↓
Qualify resource transfer reference in departmental restructuring / transfer
   ↓
Authorized departmental restructuring / transfer reviewer
~~~

# Scalability

Page by the stable resource transfer reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior resource transfer reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned serialization for plan and original/successor IDs, approved scope, checkpoint and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-C, verify the exact resource transfer reference evidence and independent status. **Restructure with outstanding obligations.** Before merging two departments, preserve historical IDs, prior postings and dated aliases. Move no unresolved responsibility automatically; activate approved successor routing only after precise mapping is verified. Changing proposal after approval or replaying after lost reply cannot redo the cutover.
