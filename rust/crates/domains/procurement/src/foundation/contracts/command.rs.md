<!-- Define scoped operation envelope and canonical semantic identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Define scoped operation envelope and canonical semantic identity.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Changed supplier under same operation conflicts

# Integration

~~~text
Authenticated command and verified payload digest
   ↓
Define scoped operation envelope and canonical semantic identity
   ↓
Procurement ingress
~~~

# Scalability

Use scoped command indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for command independently of equal values

# Resource safety

Check current authority before exposing command data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible command evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct command status

# Testing

**Proposed; NotRun.** Replay matching result once, changed payload refused
