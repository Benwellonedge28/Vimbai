<!-- Appointment authority at exact stage; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify a scoped approved appointment proposal.

# Does not own

This file does not own granting account access, pay or active job.

# Invariants

Future acceptance advances application only, not operative employment.

# Integration

~~~text
Approved offer, scope and effective start proof
   ↓
Appointment authority at exact stage
   ↓
Appointment lifecycle
~~~

# Scalability

Lookup exact approval by scoped request.

# Determinism

Pin operative date and approval revision separately.

# Resource safety

Refuse early action and keep private refs restricted.

# Errors

NotYetOperative, ScopeDenied.

# Serialization

Keep approval and separately qualified start refs.

# Testing

**Proposed; NotRun.** Before start, no live job or pay line.
