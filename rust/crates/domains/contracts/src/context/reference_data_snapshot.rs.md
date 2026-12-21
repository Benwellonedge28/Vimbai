<!-- Party-role crosswalk verification; planned design only, no implementation claimed. -->

# Ownership

This file owns reference snapshot and edition linkage before cutover.

# Does not own

This file does not own reissuing or reposting migrated source records.

# Invariants

Compare signed editions and exact party roles; totals and counts alone cannot qualify

# Integration

~~~text
Migration source and target pinned views
   ↓
Party-role crosswalk verification
   ↓
Cutover verification
~~~

# Scalability

page scoped links with stable identity ordering

# Determinism

pin both cuts and approved crosswalk edition

# Resource safety

keep legacy route active on wrong party binding

# Errors

CrosswalkMismatch, SnapshotIncomplete

# Serialization

source and destination role references and disposition

# Testing

**Proposed; NotRun.** Matched counts and totals with one wrong party block cutover.
