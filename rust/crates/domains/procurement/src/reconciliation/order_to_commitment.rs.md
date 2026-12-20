<!-- Compare named order and independently admitted capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare named order and independently admitted capacity.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Counts, units and scoped owner stages remain distinct; never promote observed receipts into acceptance. Competing8+8 against12 only one qualified.

# Integration

~~~text
Qualified scoped order to commitment source and exact declared references
   ↓
Compare named order and independently admitted capacity
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped order to commitment records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating order to commitment

# Resource safety

Verify live grant before order to commitment refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched order to commitment keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and order to commitment result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Competing8+8 against12 only one qualified
