<!-- Keep position history; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose historical location refs with lineage.

# Does not own

This file does not own Current qualified physical custody.

# Invariants

New positions cannot retrospectively change completed assessments

# Integration

~~~text
Location assignment revisions
   ↓
Keep position history
   ↓
History export
~~~

# Scalability

Page at stable cut

# Determinism

Order by version and effective time

# Resource safety

Redact out-of-scope histories

# Errors

Missing location revision means incomplete history

# Serialization

Old and current location refs distinct

# Testing

**Proposed; NotRun.** Verify historical position preserved after move
