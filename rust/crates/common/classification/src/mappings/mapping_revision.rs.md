## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `ConceptMapping` in `mappings/mapping.rs`, with its evidence and its source and target editions.

<!-- Immutable classification mapping revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned lineage for scoped approved crosswalk changes.

# Does not own

This file does not own rewriting past reports or modifying source schemes.

# Invariants

New crosswalk edition must preserve historical reference and cutover scopes. Local overlays cannot replace canonical term for other tenants.

# Integration

~~~text
Reviewed crosswalk and qualified scope edition
   ↓
Immutable classification mapping revisions
   ↓
As-of mapping reader
~~~

# Scalability

Page revision lineage per source scheme.

# Determinism

Use exact previous/current revision refs.

# Resource safety

Reject foreign scope or silent latest fallback.

# Errors

StaleRevision and UnknownPredecessor differ.

# Serialization

Record mapping ID, immutable predecessor and scope/validity metadata.

# Testing

**Proposed; NotRun.** After local rename tenant A's old report is unchanged and tenant B still sees canonical mapping.
