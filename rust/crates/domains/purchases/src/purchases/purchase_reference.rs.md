<!-- Read exact scoped purchase identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Read exact scoped purchase identity.

# Does not own

This file does not own The authorities behind qualified purchase owner reference, financial settlement, or ledger posting.

# Invariants

Same supplier invoice number can't rebind across Books

# Integration

~~~text
Qualified purchase owner reference
   ↓
Read exact scoped purchase identity
   ↓
Acquisition consumers
~~~

# Scalability

Index or page only scoped purchase reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchase reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchase reference

# Testing

**Proposed; NotRun.** Market Supply identical invoice numbers remain distinct
