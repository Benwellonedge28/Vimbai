<!-- Historical object lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot reads by stable object and recorded revision.

# Does not own

This file does not own changing object names or replaying captures.

# Invariants

Resolve capture’s pinned object version despite later display rename; foreign matching label is no identity

# Integration

~~~text
Cost capture lineage
   ↓
Historical object lookup
   ↓
History readers
~~~

# Scalability

keyset-page object revisions

# Determinism

stable order by revision and ID

# Resource safety

stop with incomplete coverage on cutoff expiration

# Errors

UnknownRevision, WrongScope

# Serialization

object ID and captured display revision

# Testing

**Proposed; NotRun.** Rename after capture still retrieves the original revision; equal label in another Book never binds.
