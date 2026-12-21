<!-- Track authorized subcontractor evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Track authorized subcontractor evidence.

# Does not own

This file does not own The authorities behind approved scoped subcontractor and dispatch, financial settlement, or ledger posting.

# Invariants

Subcontractor dispatch cannot prove acceptance

# Integration

~~~text
Approved scoped subcontractor and dispatch
   ↓
Track authorized subcontractor evidence
   ↓
Receipt review
~~~

# Scalability

Index or page only scoped subcontractor reference records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing subcontractor reference evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for subcontractor reference

# Testing

**Proposed; NotRun.** Unqualified alternate-party fact leaves held item unresolved
