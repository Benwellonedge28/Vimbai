<!-- Link scoped charge allocation proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Link scoped charge allocation proof.

# Does not own

This file does not own The authorities behind approved charge and calculation receipt, financial settlement, or ledger posting.

# Invariants

Sum once and reject duplicate embedded components

# Integration

~~~text
Approved charge and calculation receipt
   ↓
Link scoped charge allocation proof
   ↓
Cost review
~~~

# Scalability

Index or page only scoped allocation reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing allocation reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for allocation reference

# Testing

**Proposed; NotRun.** USD0.01 plus0.02 exactly0.03 with duplicate rejected
