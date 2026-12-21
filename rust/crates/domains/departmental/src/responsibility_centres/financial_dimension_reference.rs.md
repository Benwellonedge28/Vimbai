<!-- Qualify financial dimension reference in departmental responsibility centres; planned design only, no implementation claimed. -->

# Ownership

This file owns financial dimension reference administrative evidence status, stable source links and retained decisions in departmental responsibility centres.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Resolve Accounting-owned dimension/edition; centre ID itself not chart account. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped responsibility centres source references
   ↓
Qualify financial dimension reference in departmental responsibility centres
   ↓
Authorized departmental responsibility centres reviewer
~~~

# Scalability

Page by the stable financial dimension reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior financial dimension reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned serialization for centre type, scope, owning roles and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-E, verify the exact financial dimension reference evidence and independent status. **Historical accounting dimensions.** Map one qualified department to different authorised accounting dimensions before/after a date. Old transactions retain their posted dimension. Current structure or renamed manager can't reclassify past journals; unknown dimension mapping blocks new requests explicitly.
