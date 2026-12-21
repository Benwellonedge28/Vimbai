<!-- Capture exact unsupported Money residual and source ids; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture exact unsupported Money residual and source ids.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 2.50 difference not posted.

# Integration

~~~text
Qualified scoped discrepancy source and exact declared references
   ↓
Capture exact unsupported Money residual and source ids
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped discrepancy records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating discrepancy

# Resource safety

Verify live grant before discrepancy refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched discrepancy keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and discrepancy result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 2.50 difference not posted
