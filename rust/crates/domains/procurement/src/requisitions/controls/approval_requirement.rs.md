<!-- Require requisition approval; planned design only, no implementation claimed. -->

# Ownership

This file owns Enforce independent requisition and order decisions.

# Does not own

This file does not own Policy assignment or Ledger.

# Invariants

Approved demand cannot bypass downstream decision gate

# Integration

~~~text
Workflow proof and requirement revision
   ↓
Require requisition approval
   ↓
Requisition conversion
~~~

# Scalability

Evaluate per revision and reuse read-only proof

# Determinism

Separate action namespaces for approvals

# Resource safety

No order write on failure

# Errors

Fail missing order approval before issuing

# Serialization

Scope, purpose and revision

# Testing

**Proposed; NotRun.** Approved 12-unit requisition lacks ordering authority
