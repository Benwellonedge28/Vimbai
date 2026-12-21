# Ownership

This file owns routing initial and resumed scoped page requests and returning their continuation or terminal receipt.

# Does not own

This file does not own authorization grants, snapshots or financial meaning.

# Invariants

Reject resume before reading rows when the original cut, current grant or order comparator no longer admits the request.

# Integration

~~~text
scoped query service
   ↓
pagination module
   ↓
scoped result reader
~~~

# Scalability

A configurable page budget limits work per response, not the total qualifying rows; emit continuation only after establishing the next view is qualified.

# Determinism

Use a total order of (sort_key, stable_id) over one pinned cut; a usable index may accelerate but must not alter that order.

# Resource safety

Release the cursor lease at terminal result or refusal; do not expose rows fetched under an invalid scope.

# Errors

ScopeRevoked, CutUnavailable and ComparatorMismatch return before rows or a refreshed cursor.

# Serialization

Version the cursor recipe: cut_id, scope_id, query_revision, sort_key and stable_id. Keep terminal and continuation variants distinct.

# Testing

Proposed; NotRun. DB110-11: return page A, then publish B and revoke the reader before resume. Return ScopeRevoked with zero rows or new continuation. On the same qualified cut, tied keys appear exactly once with or without the covering index.

Provenance: pinned owner source, line 1702; original design case `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#DB110-11`.
