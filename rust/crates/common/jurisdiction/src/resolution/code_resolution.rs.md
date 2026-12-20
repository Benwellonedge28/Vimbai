<!-- Register-qualified territory codes; planned design only, no implementation claimed. -->

# Ownership

This file owns territory code lookup within a declared registry and edition.

# Does not own

This file does not own licensing or tax decisions.

# Invariants

Retain original spelling and keep matches across unqualified registers ambiguous

# Integration

~~~text
Code and pinned registers
   ↓
Register-qualified territory codes
   ↓
Jurisdiction reference readers
~~~

# Scalability

Index by registry and code; page matches

# Determinism

Use the pinned edition instead of import order

# Resource safety

Authorize registry scope before returning matches

# Errors

Ambiguous, NotFound and EditionUnavailable differ

# Serialization

Registry, edition and original text

# Testing

**Proposed; NotRun.** Two registries use 012; without scope the result is ambiguous, with A/S1 it preserves the leading zero.
