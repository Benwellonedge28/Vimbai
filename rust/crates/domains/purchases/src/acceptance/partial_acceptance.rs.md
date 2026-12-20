<!-- Store exact qualified quantity subset without extrapolation; planned design only, no implementation claimed. -->

# Ownership

This file owns Store exact qualified quantity subset without extrapolation.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Remaining authorized amount includes received-but-held unit

# Integration

~~~text
Independent accepted and hold evidence
   ↓
Store exact qualified quantity subset without extrapolation
   ↓
Purchase report
~~~

# Scalability

Use scoped partial acceptance indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for partial acceptance independently of equal values

# Resource safety

Check current authority before exposing partial acceptance data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible partial acceptance evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct partial acceptance status

# Testing

**Proposed; NotRun.** 12 minus9 =3 not accepted, include held1
