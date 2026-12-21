<!-- Legacy Book mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns evidence-backed mapping from existing Book catalogue identities.

# Does not own

This file does not own changing Book ownership or creating a default profile.

# Invariants

Keep distinct Hustle and Sole Trader IDs; unsupported legacy Business remains unresolved without qualified crosswalk evidence.

# Integration

~~~text
Legacy catalogue and approved crosswalk
   ↓
Legacy Book mapping
   ↓
Book-profile resolver
~~~

# Scalability

Page source-scoped records.

# Determinism

Pin source IDs and crosswalk edition, not names.

# Resource safety

Preserve original profiles on incomplete mapping.

# Errors

Unmapped, Ambiguous and Conflict differ.

# Serialization

Store original identity, mapping edition and optional resolved ID.

# Testing

**Proposed; NotRun.** Verify legacy Business does not become Sole Trader by default and Hustle retains its ID.
