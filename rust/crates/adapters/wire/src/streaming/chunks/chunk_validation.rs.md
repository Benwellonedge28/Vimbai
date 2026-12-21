<!-- Chunk coverage detects conflicting repeat ranges; planned design only, no implementation claimed. -->

# Ownership

This file owns checked transfer offsets and allowed repeat evidence.

# Does not own

This file does not own activating persistent records or proving owner effect.

# Invariants

Each range independently matches immutable manifest. Duplicate equal accepted range is redundant; disagreeing overlap or out-of-bounds fails without changing prior progress. Valid partial pieces never establish complete content.

# Integration

~~~text
Manifest and staged ranges
   ↓
Chunk coverage detects conflicting repeat ranges
   ↓
Wire completeness and storage staging
~~~

# Scalability

Bound buffers and track disjoint validated ranges.

# Determinism

Pin exact stream/schema edition and range sort order.

# Resource safety

Use established integrity verification and bounds checks.

# Errors

RangeConflict, MissingRanges, ManifestChanged.

# Serialization

Stream/manifest edition, offsets, checked length and coverage.

# Testing

**Proposed; NotRun.** Two of three ranges may arrive out of order; duplicate first is no-op; disagreeing repeat fails, and final missing prevents Complete.
