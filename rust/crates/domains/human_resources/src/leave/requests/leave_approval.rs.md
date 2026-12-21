<!-- Request and consumption separation; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact approved leave request status.

# Does not own

This file does not own silently debiting entitlement or paying encashment.

# Invariants

Request 0.75 against 2.50 stays proposal; actual committed consumption owner effect 1.75 occurs once.

# Integration

~~~text
Leave application and version-bound approval
   ↓
Request and consumption separation
   ↓
Leave movement admission
~~~

# Scalability

Page current approvals by entitlement scope.

# Determinism

Pin quantity unit and revision.

# Resource safety

Missing amount is not zero; no approval inference.

# Errors

QuantityUnknown, ApprovalPending.

# Serialization

Store request and independently admitted consumption links.

# Testing

**Proposed; NotRun.** Draft 2.50 unchanged; accepted movement once reaches 1.75.
