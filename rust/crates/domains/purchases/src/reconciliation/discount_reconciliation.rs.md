<!-- Balance explicit exact discount evidence and currency; planned design only, no implementation claimed. -->

# Ownership

This file owns Balance explicit exact discount evidence and currency.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Use exact scoped Money and canonical source components; no implicit currency conversion or duplicated charge. 0.03 allocation0.01+0.02 once.

# Integration

~~~text
Qualified scoped discount reconciliation source and exact declared references
   ↓
Balance explicit exact discount evidence and currency
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped discount reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating discount reconciliation

# Resource safety

Verify live grant before discount reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched discount reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and discount reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 0.03 allocation0.01+0.02 once
