<!-- Unit snapshot comparison checks referenced conversion graph; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification of successor registry consistency and preserved prior edition.

# Does not own

This file does not own publishing registry without authority or recasting historical quantities.

# Invariants

Compare every required unit ID and conversion reference under authorized source cut. Counts alone cannot prove a valid graph; missing referenced unit prevents successor activation. Older pinned readers retain the old manifest and exact prior results while successor stages.

# Integration

~~~text
Prior and proposed registry manifests
   ↓
Unit snapshot comparison checks referenced conversion graph
   ↓
Registry review and unit conversion
~~~

# Scalability

Page complete ID and edge sets at bounded cut.

# Determinism

Freeze snapshot IDs and required graph closure before comparison.

# Resource safety

Keep prior generation safe until valid activation; no fallback from unresolved factor.

# Errors

ReferencedUnitMissing, SnapshotBasisMismatch, ComparisonIncomplete.

# Serialization

Old/new IDs, verified reference frontier and mismatch detail.

# Testing

**Proposed; NotRun.** S1 stays readable while S2 misses required unit; corrected S2 can later qualify without changing S1 replay.
