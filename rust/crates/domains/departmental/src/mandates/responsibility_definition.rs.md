<!-- Explicit outstanding obligation ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact responsibility mapping or unresolved status.

# Does not own

This file does not own closing or transferring obligation by title.

# Invariants

Old department ID and outstanding item stay linked until qualified exact mapping.

# Integration

~~~text
Source mandate, historical owner and explicit approval map
   ↓
Explicit outstanding obligation ownership
   ↓
Restructure owner
~~~

# Scalability

Stream obligation identities and distinctions.

# Determinism

Pin mapping revision and effective cut.

# Resource safety

Do not move unresolved records.

# Errors

ResponsibilityUnmapped.

# Serialization

Keep previous owner and optional admitted successor.

# Testing

**Proposed; NotRun.** Merger with unresolved responsibility shows proof gap not changed holder.
