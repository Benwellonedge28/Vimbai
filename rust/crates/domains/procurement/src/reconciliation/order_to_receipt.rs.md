<!-- Compare issued order basis and qualified receiving quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare issued order basis and qualified receiving quantity.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 12 ordered10 received.

# Integration

~~~text
Qualified scoped order to receipt source and exact declared references
   ↓
Compare issued order basis and qualified receiving quantity
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped order to receipt records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating order to receipt

# Resource safety

Verify live grant before order to receipt refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched order to receipt keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and order to receipt result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 12 ordered10 received
