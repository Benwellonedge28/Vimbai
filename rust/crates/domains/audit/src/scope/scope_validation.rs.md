<!-- Audit procedure scope validation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking matching engagement, Book and reviewed procedure scope before admission.

# Does not own

This file does not own authorizing control effects or issuing access.

# Invariants

A same-name issue from another scope cannot qualify, and absent required review stays blocked.

# Integration

~~~text
Typed procedure and verified engagement scope
   ↓
Audit procedure scope validation
   ↓
Audit admission
~~~

# Scalability

Check stable scope refs by indexed key.

# Determinism

Pin exact procedure and scope edition.

# Resource safety

Do not reveal foreign-scope engagement data.

# Errors

ScopeMismatch, ScopeUnavailable and TransitionDenied differ.

# Serialization

Record only eligible scope, procedure and authority decision refs.

# Testing

**Proposed; NotRun.** Attach work from another engagement with identical name; no admission or related record visibility.
