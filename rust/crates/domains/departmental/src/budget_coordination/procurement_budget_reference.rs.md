<!-- Qualify procurement budget reference in departmental budget coordination; planned design only, no implementation claimed. -->

# Ownership

This file owns procurement budget reference administrative evidence status, stable source links and retained decisions in departmental budget coordination.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind approved purchase funding and named scope, not purchase/expense authorisation. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped budget coordination source references
   ↓
Qualify procurement budget reference in departmental budget coordination
   ↓
Authorized departmental budget coordination reviewer
~~~

# Scalability

Page by the stable procurement budget reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior procurement budget reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned serialization for budget IDs, approved periods, exact currency and independent commitment outcomes. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** At Rev176 D134-G, verify the exact procurement budget reference evidence and independent status. **Committed budget versus actuals.** Approved USD 100 baseline and confirmed USD 30 reservation leave qualified USD 70 availability if Budgeting says so; no posted spend yet. A concurrent attempt on last funds loses under owner guard. Change amount or scope invalidates approval; qualified release does not equal spent.
