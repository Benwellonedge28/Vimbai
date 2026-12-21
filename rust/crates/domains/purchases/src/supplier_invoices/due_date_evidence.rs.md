<!-- Qualified declared due date bound to exact invoice identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified declared due date bound to exact invoice identity.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Approved demand is not order authority; matching labels across scopes do not establish identity. Same number different Book must not substitute due date.

# Integration

~~~text
Qualified scoped due date evidence source and exact declared references
   ↓
Qualified declared due date bound to exact invoice identity
   ↓
purchases supplier_invoices review and audit
~~~

# Scalability

Index scoped due date evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating due date evidence

# Resource safety

Verify live grant before due date evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched due date evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and due date evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Same number different Book must not substitute due date
