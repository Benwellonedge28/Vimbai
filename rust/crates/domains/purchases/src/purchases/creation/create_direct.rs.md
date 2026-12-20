<!-- Create direct acquisition intent; planned design only, no implementation claimed. -->

# Ownership

This file owns Create direct acquisition intent.

# Does not own

This file does not own The authorities behind authorized actor and scoped evidence, financial settlement, or ledger posting.

# Invariants

Direct path still separates observed and accepted

# Integration

~~~text
Authorized actor and scoped evidence
   ↓
Create direct acquisition intent
   ↓
Direct workflow
~~~

# Scalability

Index or page only scoped create direct records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing create direct evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for create direct

# Testing

**Proposed; NotRun.** Held one among ten observed never accepted automatically
