<!-- Scoped issuer invoice identity and source version; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped issuer invoice identity and source version.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Approved demand is not order authority; matching labels across scopes do not establish identity. Same number and vendor name in two Books stay separate.

# Integration

~~~text
Qualified scoped supplier invoice reference source and exact declared references
   ↓
Scoped issuer invoice identity and source version
   ↓
purchases supplier_invoices review and audit
~~~

# Scalability

Index scoped supplier invoice reference records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating supplier invoice reference

# Resource safety

Verify live grant before supplier invoice reference refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched supplier invoice reference keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and supplier invoice reference result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Same number and vendor name in two Books stay separate
