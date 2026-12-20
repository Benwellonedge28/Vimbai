<!-- Scoped asset identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable Book-scoped AssetId minting and alias lookup.

# Does not own

This file does not own ownership decisions or global serial uniqueness.

# Invariants

External serials are evidence, not durable identity; identical displays within one Book can identify distinct assets

# Integration

~~~text
Asset register intake
   ↓
Scoped asset identity
   ↓
Scoped register queries
~~~

# Scalability

Index scoped ID separately from many-to-one external aliases

# Determinism

Issuer and scheme are part of alias lookup

# Resource safety

Ambiguous query never resolves by first row

# Errors

AmbiguousAlias when multiple visible candidates remain

# Serialization

AssetId plus BookId and alias scheme

# Testing

**Proposed; NotRun.** Two same-serial lease and owned records remain distinct; query by ID returns one.
