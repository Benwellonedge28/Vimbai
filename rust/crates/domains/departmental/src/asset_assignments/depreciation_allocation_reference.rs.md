<!-- Depreciation allocation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped depreciation allocation reference boundary. Reference the approved allocation outcome in the correct period/Book; usage alone cannot create depreciation.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Reference the approved allocation outcome in the correct period/Book; usage alone cannot create depreciation. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

~~~text
Asset register and custodian
   ↓
Depreciation allocation reference
   ↓
Departmental asset responsibility
~~~

# Scalability

No semantic limit is imposed on valid asset assignments records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by resource identity, effective interval start, owner receipt ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `asset_ref`, `assignment_ref`, `custodian_ref`, `interval`, `source_receipt`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Exercise a qualified depreciation allocation reference record followed by a minimal counterexample violating this rule: Reference the approved allocation outcome in the correct period/Book; usage alone cannot create depreciation. Assert changed references only on the allowed branch and no extra owner effects after replay.
