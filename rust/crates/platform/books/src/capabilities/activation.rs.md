<!-- Activation evidence presentation; planned design only, no implementation claimed. -->

# Ownership

This file owns activation evidence presentation for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Show activation only with qualified owner result.

# Integration

~~~text
Scoped activation evidence presentation evidence
   ↓
Activation evidence presentation
   ↓
Book view restricted to activation evidence presentation
~~~

# Scalability

Load only the required keyed activation evidence presentation rows at the requested cutoff.

# Determinism

Pin scope and version for activation evidence presentation and retain old Book revisions.

# Resource safety

Do not expose activation evidence presentation rows from a foreign Book or act on missing evidence.

# Errors

MissingActivationEvidence, WrongBook.

# Serialization

Version activation evidence presentation with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Pending capability decision produces pending not visible active.

## As built, 2027-01-02

Built in `activation.rs`. Tested by `only_the_owners_yes_shows_it_on`.
