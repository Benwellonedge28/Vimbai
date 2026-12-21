<!-- Local-time gap classification; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguishing genuine transition gap from unavailable timezone data.

# Does not own

This file does not own guessing hidden offset or shifting by default.

# Invariants

Zero candidates within qualified coverage indicates gap, not an epoch, whereas unavailable coverage cannot establish gap.

# Integration

~~~text
Pinned zone dataset and local civil fields
   ↓
Local-time gap classification
   ↓
Strict timestamp parser
~~~

# Scalability

Bound transitions queried by admitted coverage windows.

# Determinism

Freeze dataset and requested local date.

# Resource safety

Do not fallback to host timezone or jump automatically.

# Errors

NonexistentTime and UnknownCoverage differ.

# Serialization

Retain requested local fields, source date bounds and gap status.

# Testing

**Proposed; NotRun.** Zone/Test March fixture at 02:30 has no candidate; missing dataset reports unsupported instead.
