## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `ConceptMapping` and `crosswalk`; no published correspondence table is bundled.

<!-- Crosswalk original source edition; planned design only, no implementation claimed. -->

# Ownership

This file owns pinning the source classification snapshot for a crosswalk.

# Does not own

This file does not own changing source vocabulary or adopting a current overlay retroactively.

# Invariants

Published crosswalk replay depends on original approved source revision; later tenant overlays cannot alter existing qualified outputs.

# Integration

~~~text
Versioned source catalogue and approved crosswalk
   ↓
Crosswalk original source edition
   ↓
Crosswalk replay
~~~

# Scalability

Page dependencies under fixed original cutoff.

# Determinism

Pin source and overlay editions separately.

# Resource safety

Avoid broad source refresh for protected historical reads.

# Errors

OriginalEditionUnavailable and CrosswalkMismatch differ.

# Serialization

Store source edition identity and authorized overlay scope.

# Testing

**Proposed; NotRun.** Historical report points to old node names despite subsequent local rename.
