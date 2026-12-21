<!-- Compare stage-specific exact units and quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare stage-specific exact units and quantities.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 12 ordered,10 received,9 accepted,1 held.

# Integration

~~~text
Qualified scoped quantity source and exact declared references
   ↓
Compare stage-specific exact units and quantities
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped quantity records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating quantity

# Resource safety

Verify live grant before quantity refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched quantity keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and quantity result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 12 ordered,10 received,9 accepted,1 held
