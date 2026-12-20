<!-- Exactly-once project registration; planned design only, no implementation claimed. -->

# Ownership

This file owns admit project identity under approved charter revision.

# Does not own

This file does not own starting execution.

# Invariants

R3 approval cannot register changed R4; current qualified registration is one effect after retry.

# Integration

~~~text
Exact approved charter and scoped original operation
   ↓
Exactly-once project registration
   ↓
Project registry
~~~

# Scalability

Index stable identity by Book.

# Determinism

Compare charter digest and expected approval edition.

# Resource safety

Refuse stale or changed payload before mutation.

# Errors

ApprovalMismatch, IntentConflict.

# Serialization

Store charter, project ID and owner receipt.

# Testing

**Proposed; NotRun.** Retry valid creation after loss; one project only.
