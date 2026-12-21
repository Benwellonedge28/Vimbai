<!-- Stage unapproved proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage unapproved proposal.

# Does not own

This file does not own The authorities behind scoped editor and qualified reference envelope, financial settlement, or ledger posting.

# Invariants

No reservation or receipt from draft success

# Integration

~~~text
Scoped editor and qualified reference envelope
   ↓
Stage unapproved proposal
   ↓
Draft review queue
~~~

# Scalability

Index or page only scoped create draft records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing create draft evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for create draft

# Testing

**Proposed; NotRun.** Supplier edit after old approval remains draft
