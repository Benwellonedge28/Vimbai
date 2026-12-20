<!-- Durable publication state evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns describe committed event and separately pending dispatch.

# Does not own

This file does not own claiming consumer work or sending.

# Invariants

Commit and lost reply yields one event with pending publication, not duplicate.

# Integration

~~~text
Scoped original event receipt and pending intent ref
   ↓
Durable publication state evidence
   ↓
Operational report
~~~

# Scalability

Page exact event and publication refs.

# Determinism

Pin original semantic identity and owner cut.

# Resource safety

Outage or absent relay not business failure.

# Errors

PublicationPending, OwnerOutcomeUnknown.

# Serialization

Retain both durable and pending phases.

# Testing

**Proposed; NotRun.** Drop reply before relay; proof remains one durable event.
