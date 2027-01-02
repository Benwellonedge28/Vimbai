<!-- Deactivation projection; planned design only, no implementation claimed. -->

# Ownership

This file owns deactivation projection for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Loss of paid action does not delete authorized visible history.

# Integration

~~~text
Scoped deactivation projection evidence
   ↓
Deactivation projection
   ↓
Book view restricted to deactivation projection
~~~

# Scalability

Load only the required keyed deactivation projection rows at the requested cutoff.

# Determinism

Pin scope and version for deactivation projection and retain old Book revisions.

# Resource safety

Do not expose deactivation projection rows from a foreign Book or act on missing evidence.

# Errors

MissingDeactivationEvidence, WrongBook.

# Serialization

Version deactivation projection with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Expired paid Personal analysis blocks recompute but preserves authorized raw history.

## As built, 2027-01-02

Built in `deactivation.rs`. Tested by `losing_a_paid_feature_keeps_its_history`.
