<!-- Exact owner/issuer and source record provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact owner/issuer and source record provenance.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Approved demand is not order authority; matching labels across scopes do not establish identity. Equal invoice labels don't merge across suppliers.

# Integration

~~~text
Qualified scoped provenance source and exact declared references
   ↓
Exact owner/issuer and source record provenance
   ↓
purchases evidence review and audit
~~~

# Scalability

Index scoped provenance records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating provenance

# Resource safety

Verify live grant before provenance refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched provenance keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and provenance result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Equal invoice labels don't merge across suppliers
