<!-- Compare qualified demand to actual accepted order proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare qualified demand to actual accepted order proof.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Approved demand is not order authority; matching labels across scopes do not establish identity. Approved demand12 without order rights no order.

# Integration

~~~text
Qualified scoped requirement to order source and exact declared references
   ↓
Compare qualified demand to actual accepted order proof
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped requirement to order records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating requirement to order

# Resource safety

Verify live grant before requirement to order refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched requirement to order keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and requirement to order result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Approved demand12 without order rights no order
