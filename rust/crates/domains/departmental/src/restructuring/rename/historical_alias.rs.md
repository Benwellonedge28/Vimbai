<!-- Rename retains original history; planned design only, no implementation claimed. -->

# Ownership

This file owns append authorized dated alias with prior current name retained historically.

# Does not own

This file does not own changing department identity or role grants.

# Invariants

Existing reporting should resolve old alias at original interval; department keeps canonical ID.

# Integration

~~~text
Approved exact rename and historical reporting cut
   ↓
Rename retains original history
   ↓
Rename mutation guard
~~~

# Scalability

Index qualified names by entity/date.

# Determinism

Pin original before/after epoch and exact identity.

# Resource safety

Never borrow alias across entities.

# Errors

AliasIntervalConflict.

# Serialization

Store prior/next alias versions with one canonical ID.

# Testing

**Proposed; NotRun.** Rename with reports, old history remains reproducible.
