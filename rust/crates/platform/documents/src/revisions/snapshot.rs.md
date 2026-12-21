<!-- Exact revision snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns binding admitted content and metadata to one immutable cut.

# Does not own

This file does not own release and publication rights.

# Invariants

Metadata and content in one qualified snapshot use the same revision.

# Integration

~~~text
Revision and metadata stores
   ↓
Exact revision snapshot
   ↓
Evidence verifier
~~~

# Scalability

Stream artifact and bounded manifest.

# Determinism

Pin all inputs to captured revision.

# Resource safety

An interrupted read yields an incomplete snapshot.

# Errors

MissingBytes differs from CutMismatch.

# Serialization

Store revision ref, exact cut and artifact manifest reference.

# Testing

**Proposed; NotRun.** R1 bytes paired with R2 metadata cannot certify a snapshot.
