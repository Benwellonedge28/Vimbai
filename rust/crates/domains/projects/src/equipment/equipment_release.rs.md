<!-- Independent equipment readiness proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify verified administrative release decision.

# Does not own

This file does not own operating equipment or clearing inventory.

# Invariants

Work-order completion alone does not return resource to service.

# Integration

~~~text
Maintenance and distinct authorized release receipt
   ↓
Independent equipment readiness proof
   ↓
Project availability view
~~~

# Scalability

Resolve per equipment/version scope.

# Determinism

Require exact scope and live restriction history.

# Resource safety

No control commands or inventory effects.

# Errors

ReleaseUnverified.

# Serialization

Keep work completion and release proof distinct.

# Testing

**Proposed; NotRun.** Work complete with no release keeps unavailable.
