<!-- Legacy leave unit comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact historical quantity roles and permitted unit conversion.

# Does not own

This file does not own assigning entitlements or activating cutover.

# Invariants

Two 1.75 labels with different or absent units do not reconcile.

# Integration

~~~text
Preserved legacy units and approved conversion evidence
   ↓
Legacy leave unit comparison
   ↓
Migration review
~~~

# Scalability

Stream source/target tuples under one cut.

# Determinism

Pin exact ratio/mapping revision.

# Resource safety

Keep old route eligible and target unqualified on mismatch.

# Errors

UnitUnknown, ConversionMismatch.

# Serialization

Retain original exact encodings and typed result.

# Testing

**Proposed; NotRun.** Identical digits with unit absent blocks cutover.
