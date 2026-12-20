<!-- Match by qualified service receipt not dispatch; planned design only, no implementation claimed. -->

# Ownership

This file owns Match by qualified service receipt not dispatch.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Qualified fact and estimate stay separate; amount or delivery-label agreement alone cannot qualify other stages. Ten dispatches and seven receipts separate.

# Integration

~~~text
Qualified scoped service match source and exact declared references
   ↓
Match by qualified service receipt not dispatch
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped service match records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating service match

# Resource safety

Verify live grant before service match refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched service match keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and service match result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Ten dispatches and seven receipts separate
