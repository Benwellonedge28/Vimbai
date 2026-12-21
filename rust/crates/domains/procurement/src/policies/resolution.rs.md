<!-- Unambiguous governing policy lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns Unambiguous governing policy lookup.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Missing scope edition can't qualify R2 modified terms.

# Integration

~~~text
Qualified scoped resolution source and exact declared references
   ↓
Unambiguous governing policy lookup
   ↓
procurement policies review and audit
~~~

# Scalability

Index scoped resolution records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating resolution

# Resource safety

Verify live grant before resolution refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched resolution keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and resolution result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Missing scope edition can't qualify R2 modified terms
