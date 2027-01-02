<!-- Versioned profile extensions; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned profile extensions for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Unknown extension stays unsupported without degrading existing Books.

# Integration

~~~text
Scoped versioned profile extensions evidence
   ↓
Versioned profile extensions
   ↓
Book view restricted to versioned profile extensions
~~~

# Scalability

Load only the required keyed versioned profile extensions rows at the requested cutoff.

# Determinism

Pin scope and version for versioned profile extensions and retain old Book revisions.

# Resource safety

Do not expose versioned profile extensions rows from a foreign Book or act on missing evidence.

# Errors

MissingExtensionEvidence, WrongBook.

# Serialization

Version versioned profile extensions with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** A custom extension cannot replace Community or Hustle ID.

## As built, 2027-01-02

Built in `extension.rs`. Tested by `an_unknown_type_is_kept_readable_and_launch_types_are_unaffected`.
