<!-- Issued document date distinct from actual work occurrence; planned design only, no implementation claimed. -->

# Ownership

This file owns Issued document date distinct from actual work occurrence.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Resolve exact original owner evidence or retain uncertainty; no new effect on replay. Three scheduled/two observed/one accepted don't collapse to invoice date.

# Integration

~~~text
Qualified scoped invoice date source and exact declared references
   ↓
Issued document date distinct from actual work occurrence
   ↓
purchases supplier_invoices review and audit
~~~

# Scalability

Index scoped invoice date records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating invoice date

# Resource safety

Verify live grant before invoice date refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched invoice date keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and invoice date result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Three scheduled/two observed/one accepted don't collapse to invoice date
