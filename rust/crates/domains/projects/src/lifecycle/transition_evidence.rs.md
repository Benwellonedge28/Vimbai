<!-- Current transition proof; planned design only, no implementation claimed. -->

# Ownership

This file owns identify exact evidence enabling approved resumption.

# Does not own

This file does not own authorizing work automatically.

# Invariants

Resume requires current release prerequisites; historic approval cannot beat cancel.

# Integration

~~~text
Approved resume candidate and current state receipt
   ↓
Current transition proof
   ↓
Transition validation
~~~

# Scalability

Validate scoped required proofs by action.

# Determinism

Pin revision, current authority and semantics.

# Resource safety

No default when owner result unknown.

# Errors

PrerequisitesUnverified, TransitionStale.

# Serialization

Keep earlier and current action proof separately.

# Testing

**Proposed; NotRun.** Cancel wins before resume; no new work release.
