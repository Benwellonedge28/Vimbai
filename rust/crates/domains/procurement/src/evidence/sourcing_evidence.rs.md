<!-- Keep evidence scope restricted before decision; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep evidence scope restricted before decision.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Require exact current version and scope; approval or score evidence cannot authorize changed intent. Unauthorized reader sees no private bid terms.

# Integration

~~~text
Qualified scoped sourcing evidence source and exact declared references
   ↓
Keep evidence scope restricted before decision
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped sourcing evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating sourcing evidence

# Resource safety

Verify live grant before sourcing evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched sourcing evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and sourcing evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Unauthorized reader sees no private bid terms
