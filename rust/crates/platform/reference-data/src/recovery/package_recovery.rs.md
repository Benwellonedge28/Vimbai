<!-- Partial dataset recovers pinned ranges; planned design only, no implementation claimed. -->

# Ownership

This file owns durable verified range progress and resume plan.

# Does not own

This file does not own sending bytes or activating partial releases.

# Invariants

Recover gaps only against original verified manifest and scope. Mismatched manifest evidence cannot fill current ranges. Prior source stays active until complete candidate qualifies.

# Integration

~~~text
Pinned package and range evidence
   ↓
Partial dataset recovers pinned ranges
   ↓
Downloader and activation review
~~~

# Scalability

Compact range sets with bounded query.

# Determinism

Pin artifact/missing range order and evidence edition.

# Resource safety

Keep partial bytes private and refuse premature publication.

# Errors

MissingRange, ManifestChanged, ActivationUnverified.

# Serialization

Checkpoint, manifest, covered ranges and original resume operation.

# Testing

**Proposed; NotRun.** Lose last chunk; only missing range requested and previous release remains active.
