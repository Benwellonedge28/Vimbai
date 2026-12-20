<!-- Retain scoped approval proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain scoped approval proof.

# Does not own

This file does not own The authorities behind qualified approval owner evidence, financial settlement, or ledger posting.

# Invariants

Vendor approval does not prove receipt or liability

# Integration

~~~text
Qualified approval owner evidence
   ↓
Retain scoped approval proof
   ↓
Order preflight
~~~

# Scalability

Index or page only scoped approved supplier records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing approved supplier evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for approved supplier

# Testing

**Proposed; NotRun.** Approved vendor with no independent receipt remains unreceived
