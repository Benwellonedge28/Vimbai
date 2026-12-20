<!-- Retain demand proof distinct from order authority; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain demand proof distinct from order authority.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Approved demand is not order authority; matching labels across scopes do not establish identity. Approved need12 produces no order when purchase rights absent.

# Integration

~~~text
Qualified scoped requirement evidence source and exact declared references
   ↓
Retain demand proof distinct from order authority
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped requirement evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating requirement evidence

# Resource safety

Verify live grant before requirement evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched requirement evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and requirement evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Approved need12 produces no order when purchase rights absent
