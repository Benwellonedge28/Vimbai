<!-- Prospective category revision; planned design only, no implementation claimed. -->

# Ownership

This file owns revisioned category changes capturing explicit effective cut.

# Does not own

This file does not own legal title or accounting revaluation.

# Invariants

New classification cannot rewrite issued historical view; retain prior class

# Integration

~~~text
Qualified registry change
   ↓
Prospective category revision
   ↓
Authorized register read model
~~~

# Scalability

Partition by scoped asset and edition

# Determinism

Exact revision comparison precedes transition

# Resource safety

Append change with original operation ID

# Errors

RevisionConflict on stale base

# Serialization

PriorCategoryId, next CategoryId and effective cut

# Testing

**Proposed; NotRun.** A leased asset reclassified at rev 3 still returns leased record at rev 2.
