<!-- Admit and recover scoped application case; planned design only, no implementation claimed. -->

# Ownership

This file owns Admit and recover scoped application case.

# Does not own

This file does not own The authorities behind authorized source and applicant records, financial settlement, or ledger posting.

# Invariants

Changed intent under same ID conflicts after timeout

# Integration

~~~text
Authorized source and applicant records
   ↓
Admit and recover scoped application case
   ↓
Review queue
~~~

# Scalability

Index or page only scoped application records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing application evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for application

# Testing

**Proposed; NotRun.** Replay exact interrupted case once
