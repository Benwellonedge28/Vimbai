<!-- Work breakdown history revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact structural versions and scoped parent decisions.

# Does not own

This file does not own altering older reports.

# Invariants

Rejected cyclic reparent has no active revision; approved replacement preserves past work exactly once.

# Integration

~~~text
Old structure and qualified successor decision
   ↓
Work breakdown history revisions
   ↓
Historical breakdown projection
~~~

# Scalability

Page by stable revision/leaf identity.

# Determinism

Pin effective and recorded cuts.

# Resource safety

No erased old package scope.

# Errors

RevisionNotAdmitted.

# Serialization

Keep parent map differences and preserved source refs.

# Testing

**Proposed; NotRun.** Invalid cycle leaves current pointer unchanged.
