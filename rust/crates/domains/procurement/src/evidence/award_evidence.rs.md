<!-- Preserve qualified award proof separate from stock and payable; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve qualified award proof separate from stock and payable.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

This owner record does not establish another owner's independently qualified outcome. Award and reserve alone no receipt.

# Integration

~~~text
Qualified scoped award evidence source and exact declared references
   ↓
Preserve qualified award proof separate from stock and payable
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped award evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating award evidence

# Resource safety

Verify live grant before award evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched award evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and award evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Award and reserve alone no receipt
