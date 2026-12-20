<!-- Read register versions at a stable cut; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped query shapes for paged asset register.

# Does not own

This file does not own cross-Book federation or accounting reconciliation.

# Invariants

Page token binds filter, principal scope and register revision; never silently moves cut

# Integration

~~~text
Authorized register interface
   ↓
Read register versions at a stable cut
   ↓
Asset administration client
~~~

# Scalability

Demand-driven pages without fixed semantic cap

# Determinism

Order by immutable scoped ID at cut

# Resource safety

Recheck authorization on each page

# Errors

CursorStale or ScopeMismatch

# Serialization

Versioned cursor plus separately sourced posting status

# Testing

**Proposed; NotRun.** A newly posted event between pages does not restate first page.
