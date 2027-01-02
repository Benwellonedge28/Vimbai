<!-- Plan display evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns plan display evidence for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Commercial and access restrictions display independently.

# Integration

~~~text
Scoped plan display evidence evidence
   ↓
Plan display evidence
   ↓
Book view restricted to plan display evidence
~~~

# Scalability

Load only the required keyed plan display evidence rows at the requested cutoff.

# Determinism

Pin scope and version for plan display evidence and retain old Book revisions.

# Resource safety

Do not expose plan display evidence rows from a foreign Book or act on missing evidence.

# Errors

MissingEntitlementContextEvidence, WrongBook.

# Serialization

Version plan display evidence with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** A paid member removed from Household sees no protected capability.

## As built, 2027-01-02

Built in `entitlement_context.rs`. Tested by `a_plan_limit_and_a_role_limit_read_differently`.
