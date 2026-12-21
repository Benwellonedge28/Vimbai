<!-- Link issued item identity and edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Link issued item identity and edition.

# Does not own

This file does not own The authorities behind catalogue edition and qualified line terms, financial settlement, or ledger posting.

# Invariants

Matching amount cannot override item mismatch

# Integration

~~~text
Catalogue edition and qualified line terms
   ↓
Link issued item identity and edition
   ↓
Acquisition eligibility
~~~

# Scalability

Index or page only scoped item reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing item reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for item reference

# Testing

**Proposed; NotRun.** USD25 wrong item remains unqualified
