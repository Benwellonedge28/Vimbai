<!-- Nonposting allocation request; planned design only, no implementation claimed. -->

# Ownership

This file owns prepare qualified Costing request with exact eligible inputs.

# Does not own

This file does not own booking a journal or settling funds.

# Invariants

USD90 and certified 2:1 headcount forms request; only independent 60/30 owner result qualifies finished pool.

# Integration

~~~text
Qualified pool and approved driver proof
   ↓
Nonposting allocation request
   ↓
Costing request queue
~~~

# Scalability

Bound source set by scoped partitions.

# Determinism

Bind original intent to revisions.

# Resource safety

No financial side effects from staged request.

# Errors

RequestUnqualified, CostingOutcomeUnknown.

# Serialization

Store scope, exact native Money and proof IDs.

# Testing

**Proposed; NotRun.** Submit eligible request and ensure no posted status.
