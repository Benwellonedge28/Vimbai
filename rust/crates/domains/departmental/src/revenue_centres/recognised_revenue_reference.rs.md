<!-- Qualify recognised revenue reference in departmental revenue centres; planned design only, no implementation claimed. -->

# Ownership

This file owns recognised revenue reference administrative evidence status, stable source links and retained decisions in departmental revenue centres.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Read Accounting recognition and independent posting status at exact currency/period. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped revenue centres source references
   ↓
Qualify recognised revenue reference in departmental revenue centres
   ↓
Authorized departmental revenue centres reviewer
~~~

# Scalability

Page by the stable recognised revenue reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior recognised revenue reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned serialization for centre, exact currency/period and independent recognised/posting refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-H, verify the exact recognised revenue reference evidence and independent status. **Responsibility-centre evidence.** A department assigned to service and profit centres has approved service for seven units and qualified recognized revenue USD 50 but no posted receipt. Show separate views without doubling revenue, no settlement or recognition inferred from internal billing approval.
