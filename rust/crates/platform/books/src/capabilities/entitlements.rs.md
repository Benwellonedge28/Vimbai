<!-- Entitlement evidence binding; planned design only, no implementation claimed. -->

# Ownership

This file owns entitlement evidence binding for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Commercial state does not stand in for access grant.

# Integration

~~~text
Scoped entitlement evidence binding evidence
   ↓
Entitlement evidence binding
   ↓
Book view restricted to entitlement evidence binding
~~~

# Scalability

Load only the required keyed entitlement evidence binding rows at the requested cutoff.

# Determinism

Pin scope and version for entitlement evidence binding and retain old Book revisions.

# Resource safety

Do not expose entitlement evidence binding rows from a foreign Book or act on missing evidence.

# Errors

MissingEntitlementsEvidence, WrongBook.

# Serialization

Version entitlement evidence binding with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Paid entitlement with missing Book permission remains denied.

## As built, 2027-01-02

Built in `entitlements.rs`. Tested by `a_paid_plan_is_not_an_access_grant`.
