<!-- Work revision identity; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable revision ancestry.

# Does not own

This file does not own execution or cost effects.

# Invariants

Committed revision remains identical on replay.

# Integration

~~~text
Administrative operation receipt
   ↓
Work revision identity
   ↓
Work evidence reader
~~~

# Scalability

Resolve index by original ID.

# Determinism

Same request yields same exact revision.

# Resource safety

Unknown reply cannot generate new revision implicitly.

# Errors

RevisionConflict, OutcomeUnknown.

# Serialization

Persist opaque revision and predecessor.

# Testing

**Proposed; NotRun.** Drop reply after commit; reread same revision, not next number.
