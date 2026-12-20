<!-- As-of market observation resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns selecting an eligible edition for requested effective and knowledge times.

# Does not own

This file does not own creating a new snapshot or market data publication.

# Invariants

A correction effective earlier but received later cannot qualify in an earlier knowledge view.

# Integration

~~~text
Requested cutoffs and immutable revision history
   ↓
As-of market observation resolution
   ↓
Historical pricing reader
~~~

# Scalability

Use temporal-indexed queries bounded by source coverage.

# Determinism

Pin both as-of axes and approved source priority.

# Resource safety

Check scope before retrieving candidate values.

# Errors

NotKnownAtCutoff and EffectiveUncovered differ.

# Serialization

Persist query cutoffs, selected ref and qualification state.

# Testing

**Proposed; NotRun.** Jan 31 query retains Jan 29 original despite Feb 1 correction; later knowledge view returns corrected edition.
