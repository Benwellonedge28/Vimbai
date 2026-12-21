<!-- Classification assignment lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns recording the approved authority and source edition of a classification assignment.

# Does not own

This file does not own issuing authoritative labels or applying accounting decisions.

# Invariants

Assignment with unverified source remains recorded as proposed; matching code format cannot upgrade evidence.

# Integration

~~~text
Proposed assignment and original source reference
   ↓
Classification assignment lineage
   ↓
Authorized classifier and review
~~~

# Scalability

Page lineage by scoped assignment ID.

# Determinism

Freeze source edition and recorded status independently.

# Resource safety

Retain original proof only within authorized scope.

# Errors

SourceUnqualified and AssignmentInvalid remain distinct.

# Serialization

Store assignment ID, source authority and issue edition refs.

# Testing

**Proposed; NotRun.** Import valid-looking code from unverified catalogue and keep evidence reference without qualifying assignment.
