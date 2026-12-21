<!-- Version declared purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns Version declared purpose.

# Does not own

This file does not own The authorities behind scoped request and versioned purpose evidence, financial settlement, or ledger posting.

# Invariants

Changed purpose cannot reuse prior exact-intent proof

# Integration

~~~text
Scoped request and versioned purpose evidence
   ↓
Version declared purpose
   ↓
Approval gate
~~~

# Scalability

Index or page only scoped purchase purpose records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchase purpose evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchase purpose

# Testing

**Proposed; NotRun.** R2 purpose amendment requires fresh evidence
