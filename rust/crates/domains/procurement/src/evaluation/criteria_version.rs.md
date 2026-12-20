<!-- Track exact criteria edition for recomputation; planned design only, no implementation claimed. -->

# Ownership

This file owns Track exact criteria edition for recomputation.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Newest criteria doesn't change earlier report silently

# Integration

~~~text
Scoped approved definitions and as-of cut
   ↓
Track exact criteria edition for recomputation
   ↓
Audit report view
~~~

# Scalability

Use scoped criteria version indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for criteria version independently of equal values

# Resource safety

Check current authority before exposing criteria version data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible criteria version evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct criteria version status

# Testing

**Proposed; NotRun.** Old tie remains no-winner even after amended rule
