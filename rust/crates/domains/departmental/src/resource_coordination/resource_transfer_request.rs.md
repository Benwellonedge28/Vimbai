<!-- Request not custody; planned design only, no implementation claimed. -->

# Ownership

This file owns prepare authorized resource transfer administrative proposal.

# Does not own

This file does not own directing physical operations or mutating stock.

# Invariants

Dispatch seven and acceptance six remain separate; one unresolved cannot be reassigned by proposal.

# Integration

~~~text
Transfer intent and original inventory source refs
   ↓
Request not custody
   ↓
Resource authority review
~~~

# Scalability

Index exact request IDs and site scope.

# Determinism

Bind actor, Book and requested units.

# Resource safety

No inherited authority from requested actions.

# Errors

ResourceUnavailable, ScopeMismatch.

# Serialization

Preserve proposal and optional qualified transfer refs.

# Testing

**Proposed; NotRun.** Propose reassignment of unresolved unit; no ownership change.
