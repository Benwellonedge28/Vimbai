<!-- Immutable Book history view; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable book history view for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

A new Company is separate and cannot acquire predecessor data implicitly.

# Integration

~~~text
Scoped immutable book history view evidence
   ↓
Immutable Book history view
   ↓
Book view restricted to immutable book history view
~~~

# Scalability

Load only the required keyed immutable book history view rows at the requested cutoff.

# Determinism

Pin scope and version for immutable book history view and retain old Book revisions.

# Resource safety

Do not expose immutable book history view rows from a foreign Book or act on missing evidence.

# Errors

MissingImmutableViewEvidence, WrongBook.

# Serialization

Version immutable book history view with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Viewing new Company does not combine older Sole Trader debts.

## As built, 2027-01-02

Built in `immutable_view.rs`. Tested by `a_new_company_cannot_take_a_predecessors_data`.
