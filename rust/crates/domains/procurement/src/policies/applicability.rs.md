<!-- Rule selection by Book, purpose, and cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Rule selection by Book, purpose, and cut.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Check exact fenced revision and current authority; unknown outcomes resolve using original identity only. Ambiguous rule keeps changed order blocked.

# Integration

~~~text
Qualified scoped applicability source and exact declared references
   ↓
Rule selection by Book, purpose, and cut
   ↓
procurement policies review and audit
~~~

# Scalability

Index scoped applicability records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating applicability

# Resource safety

Verify live grant before applicability refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched applicability keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and applicability result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Ambiguous rule keeps changed order blocked
