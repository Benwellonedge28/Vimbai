<!-- Declared administrative procurement method; planned design only, no implementation claimed. -->

# Ownership

This file owns Declared administrative procurement method.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Approved demand is not order authority; matching labels across scopes do not establish identity. Selecting method plus demand approval does not issue order.

# Integration

~~~text
Qualified scoped procurement method source and exact declared references
   ↓
Declared administrative procurement method
   ↓
procurement policies review and audit
~~~

# Scalability

Index scoped procurement method records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating procurement method

# Resource safety

Verify live grant before procurement method refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched procurement method keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and procurement method result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Selecting method plus demand approval does not issue order
