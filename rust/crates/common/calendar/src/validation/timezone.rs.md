# validation/timezone.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Each type refuses what cannot be when it is made, so there is nothing to check afterwards.

<!-- Timezone reference validation for activation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking zone IDs/editions across candidate dataset references.

# Does not own

This file does not own authorizing active-pointer swap or selecting offset rules.

# Invariants

Matching item counts and archive integrity do not certify every timezone relationship; any unresolved reference keeps staging incomplete.

# Integration

~~~text
Candidate data edition and admitted zone catalogue
   ↓
Timezone reference validation for activation
   ↓
Activation verification
~~~

# Scalability

Stream exact references with bounded mismatch reporting.

# Determinism

Pin candidate and admitted zone revisions.

# Resource safety

Do not mutate current qualified dataset on failure.

# Errors

MissingZoneReference and InvalidTransitionRef differ.

# Serialization

Store candidate edition, unresolved reference and disposition.

# Testing

**Proposed; NotRun.** Same counts and integrity with one unresolved zone ref block activation.
