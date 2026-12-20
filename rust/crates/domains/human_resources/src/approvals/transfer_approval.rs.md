<!-- Scope-preserving assignment transfer approval; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact approval of future assignment interval.

# Does not own

This file does not own granting cross-Book access or altering history.

# Invariants

A change to role in one Book does not remap same-name other Book record; prior interval remains.

# Integration

~~~text
Original assignment and linked approved successor
   ↓
Scope-preserving assignment transfer approval
   ↓
HR interval guard
~~~

# Scalability

Lookup by exact subject and scope.

# Determinism

Bind effective dates and approved change revision.

# Resource safety

No effect from mismatched recipient.

# Errors

AssignmentApprovalMismatch.

# Serialization

Keep historical and proposed scopes with receipt.

# Testing

**Proposed; NotRun.** Reassign one worker and preserve other actor's assignments.
