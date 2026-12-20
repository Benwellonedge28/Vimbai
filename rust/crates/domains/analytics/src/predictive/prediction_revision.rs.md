<!-- Immutable forecast revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a prediction to its exact model edition and observation cutoff.

# Does not own

This file does not own model fitting or realized results.

# Invariants

Exclude observations after cutoff; unavailable intervals must not be encoded as zero uncertainty.

# Integration

~~~text
Approved model and as-of evidence
   ↓
Immutable forecast revisions
   ↓
Forecast reader
~~~

# Scalability

Reference frozen manifests rather than copy training corpus.

# Determinism

Pin approval, model revision and cutoff.

# Resource safety

Do not substitute newer evidence on missing model resources.

# Errors

FutureObservation and IntervalUnavailable differ.

# Serialization

Store point estimate, lower/upper bounds and typed interval state.

# Testing

**Proposed; NotRun.** A May 31 cutoff excludes June observations and an unavailable interval is not zero uncertainty.
