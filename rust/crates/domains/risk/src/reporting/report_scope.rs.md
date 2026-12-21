<!-- Report scope and current recipient binding; planned design only, no implementation claimed. -->

# Ownership

This file owns declaring permitted scope for a specific report and evaluating current recipient authority at handoff.

# Does not own

This file does not own issuing grants, publishing or sending report.

# Invariants

Historical approval remains recorded, but recipient revocation blocks release of both content and metadata.

# Integration

~~~text
Frozen report edition and current recipient decision
   ↓
Report scope and current recipient binding
   ↓
Authorized export boundary
~~~

# Scalability

Check exact recipient/edition in bounded queries.

# Determinism

Freeze approved scope and observed decision revision.

# Resource safety

Do not return title, size or existence on denial.

# Errors

Revoked, ApprovalMismatch and DecisionUnavailable differ internally.

# Serialization

Keep exact report edition and authority evidence references without payload.

# Testing

**Proposed; NotRun.** Revoke before handoff; historical approval remains but recipient cannot read bytes or title.
