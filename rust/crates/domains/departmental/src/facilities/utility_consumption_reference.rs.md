<!-- Utility consumption reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped utility consumption reference boundary. Use start/end readings and meter coverage; flag resets and incomplete intervals instead of estimating silently.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Use start/end readings and meter coverage; flag resets and incomplete intervals instead of estimating silently. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

~~~text
Facilities and utility sources
   ↓
Utility consumption reference
   ↓
Departmental space register
~~~

# Scalability

No semantic limit is imposed on valid facilities records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by resource identity, effective interval start, owner receipt ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `space_ref`, `occupancy_interval`, `dimension`, `reading_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified utility consumption reference record followed by a minimal counterexample violating this rule: Use start/end readings and meter coverage; flag resets and incomplete intervals instead of estimating silently. Assert changed references only on the allowed branch and no extra owner effects after replay.
