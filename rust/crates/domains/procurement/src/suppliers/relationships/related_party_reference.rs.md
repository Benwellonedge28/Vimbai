<!-- Carry scoped related-party evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry scoped related-party evidence.

# Does not own

This file does not own The authorities behind qualified relationship and current viewer grant, financial settlement, or ledger posting.

# Invariants

Relationship does not expand export access

# Integration

~~~text
Qualified relationship and current viewer grant
   ↓
Carry scoped related-party evidence
   ↓
Authorized reviewer
~~~

# Scalability

Index or page only scoped related party reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing related party reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for related party reference

# Testing

**Proposed; NotRun.** Revoke viewer after build and prevent disclosure
