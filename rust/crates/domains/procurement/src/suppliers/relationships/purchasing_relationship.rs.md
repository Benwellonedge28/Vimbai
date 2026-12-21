<!-- Bind separate purchasing authorization context; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind separate purchasing authorization context.

# Does not own

This file does not own The authorities behind authorized buyer-supplier relationship, financial settlement, or ledger posting.

# Invariants

General relationship never authorizes an order

# Integration

~~~text
Authorized buyer-supplier relationship
   ↓
Bind separate purchasing authorization context
   ↓
Requisition decisions
~~~

# Scalability

Index or page only scoped purchasing relationship records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchasing relationship evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchasing relationship

# Testing

**Proposed; NotRun.** Approved demand and relationship without order action still create no order
