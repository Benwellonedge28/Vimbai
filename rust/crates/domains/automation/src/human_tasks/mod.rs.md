# Ownership

This file owns the scoped human-task handoff for the exact reviewed draft revision.

# Does not own

This file does not own grant lifecycle, approval verification or downstream business application.

# Invariants

Stale approval or a revoked recipient cannot produce protected output or dispatch.

# Integration

~~~text
reviewed inert draft
   ↓
human-task handoff
   ↓
scoped task delivery
~~~

# Scalability

Stream proposed handoffs under caller budgets; denied recipients are not retried.

# Determinism

Bind draft_revision, approval_ref, recipient_scope and task_id for each comparison.

# Resource safety

Only materialize the recipient-facing view after requalifying its scope.

# Errors

DraftRevisionMismatch is internal. Scope denial does not expose metadata to the intended recipient.

# Serialization

Version internal evidence separately from the recipient-facing view.

# Testing

Proposed; NotRun. Approve R1, then change R2: no inherited approval. Revoke the recipient before dispatch of unchanged R1: no recipient-facing metadata or side effects.

Provenance: pinned owner source, line 1396; original design case `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#M`.
