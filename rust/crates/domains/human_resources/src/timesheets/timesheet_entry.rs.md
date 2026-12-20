<!-- Entry-to-assignment binding; planned design only, no implementation claimed. -->

# Ownership

This file owns link exact time interval with scoped assignment and evidence.

# Does not own

This file does not own moving hours to matching totals.

# Invariants

Hours approved for W1/A1 don't authorize W1/A2.

# Integration

~~~text
Observed interval and exact assignment ref
   ↓
Entry-to-assignment binding
   ↓
Timesheet approval
~~~

# Scalability

Index by source entry and assignment.

# Determinism

Freeze original Book and scope.

# Resource safety

No display name matching.

# Errors

AssignmentMismatch.

# Serialization

Serialize exact interval and opaque approved refs.

# Testing

**Proposed; NotRun.** Equal hours wrong assignment remains rejected.
