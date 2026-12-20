<!-- As-of primary assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify which primary assignment applies at chosen interval.

# Does not own

This file does not own deleting prior roles or changing pay.

# Invariants

New assignment uses new effective interval, leaving old primary visible at earlier cut.

# Integration

~~~text
Approved assignments and interval authority
   ↓
As-of primary assignment
   ↓
HR timeline
~~~

# Scalability

Search independently authorized worker history.

# Determinism

Use exact half-open interval and stable edition.

# Resource safety

Do not rewrite older role proof.

# Errors

AmbiguousPrimary, CoverageUnknown.

# Serialization

Keep selected owner snapshot and interval.

# Testing

**Proposed; NotRun.** Before and after reassignment yields two distinct results.
