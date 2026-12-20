<!-- Qualify transition guard in departmental lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns transition guard administrative evidence status, stable source links and retained decisions in departmental lifecycle.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Reject unauthorized conditions, stale revision or missing owner effects before mutation. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped lifecycle source references
   ↓
Qualify transition guard in departmental lifecycle
   ↓
Authorized departmental lifecycle reviewer
~~~

# Scalability

Page by the stable transition guard identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior transition guard readback state unchanged. Never infer a pass.

# Serialization

Use versioned serialization for aggregate, transition, scope and qualified effect kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-C, verify the exact transition guard evidence and independent status. **Restructure with outstanding obligations.** Before merging two departments, preserve historical IDs, prior postings and dated aliases. Move no unresolved responsibility automatically; activate approved successor routing only after precise mapping is verified. Changing proposal after approval or replaying after lost reply cannot redo the cutover.
