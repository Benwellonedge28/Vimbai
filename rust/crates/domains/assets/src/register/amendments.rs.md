<!-- Retain asset corrections; planned design only, no implementation claimed. -->

# Ownership

This file owns append-only changes to administrative register details.

# Does not own

This file does not own physical relocation or posted adjustment.

# Invariants

Correction against current version links predecessor and preserves exact component refs

# Integration

~~~text
Approved asset administrator
   ↓
Retain asset corrections
   ↓
Register timeline
~~~

# Scalability

Query edits by AssetId and revision

# Determinism

Same scoped ID/digest replays original revision

# Resource safety

No mixed component update if current revision fails

# Errors

RevisionConflict on newer component metadata

# Serialization

AssetId, expected revision, amendment digest

# Testing

**Proposed; NotRun.** An attempted two-component identity swap at equal value does not commit.
