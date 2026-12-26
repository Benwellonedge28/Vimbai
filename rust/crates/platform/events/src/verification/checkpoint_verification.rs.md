<!-- Readback of verified recovery checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact checkpoint witness from restored evidence.

# Does not own

This file does not own resuming live partition.

# Invariants

Event archive identity and checksum cannot substitute missing referenced checkpoint.

# Integration

~~~text
Staged archive exact bytes and independent checkpoint owner proof
   ↓
Readback of verified recovery checkpoint
   ↓
Restore review
~~~

# Scalability

Examine referential coverage in bounded pages.

# Determinism

Pin checkpoint scope, lease epoch and offset.

# Resource safety

No accepting partial restore as fully writable.

# Errors

CoverageIncomplete, CheckpointUnverified.

# Serialization

Preserve digest, checkpoint refs and missing evidence.

# Testing

**Proposed; NotRun.** Archive correct event bytes missing checkpoint: blocked.
