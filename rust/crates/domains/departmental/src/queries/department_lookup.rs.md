<!-- Scoped query by stable department ID; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve department and historical aliases within exact legal scope.

# Does not own

This file does not own granting membership or renaming records.

# Invariants

Same code another legal entity remains separate and profile alone does not authorize reads.

# Integration

~~~text
Requested Book/entity ID and current read grant
   ↓
Scoped query by stable department ID
   ↓
Department detail view
~~~

# Scalability

Lookup scoped canonical ID, not global code.

# Determinism

Apply historical aliases only under original intervals.

# Resource safety

No existence exposure to denied caller.

# Errors

NotAuthorized, AmbiguousAlias.

# Serialization

Store private scope filter and original ID.

# Testing

**Proposed; NotRun.** Same code across entities returns only authorized one.
