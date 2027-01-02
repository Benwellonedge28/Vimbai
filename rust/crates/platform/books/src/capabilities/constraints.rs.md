<!-- Capability scope restrictions; planned design only, no implementation claimed. -->

# Ownership

This file owns capability scope restrictions for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Action scope remains independently constrained.

# Integration

~~~text
Scoped capability scope restrictions evidence
   ↓
Capability scope restrictions
   ↓
Book view restricted to capability scope restrictions
~~~

# Scalability

Load only the required keyed capability scope restrictions rows at the requested cutoff.

# Determinism

Pin scope and version for capability scope restrictions and retain old Book revisions.

# Resource safety

Do not expose capability scope restrictions rows from a foreign Book or act on missing evidence.

# Errors

MissingConstraintsEvidence, WrongBook.

# Serialization

Version capability scope restrictions with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Community restricted-purpose indication does not permit unrelated payout.

## As built, 2027-01-02

Built in `constraints.rs`. Tested by `a_granted_capability_stays_in_its_scope`.
