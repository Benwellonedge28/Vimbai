<!-- Guard suspended/canceled transition; planned design only, no implementation claimed. -->

# Ownership

This file owns verify allowed current transition and proof scope.

# Does not own

This file does not own performing work or financial effects.

# Invariants

A stale resume cannot bypass canceled state or imply release.

# Integration

~~~text
Expected lifecycle revision and current grant
   ↓
Guard suspended/canceled transition
   ↓
Transition admission
~~~

# Scalability

Apply guard per project key.

# Determinism

Freeze transition-edge rules and current revision.

# Resource safety

Check prerequisites before mutating.

# Errors

TransitionNotAllowed, RevisionConflict.

# Serialization

Persist allowed result and receipt links.

# Testing

**Proposed; NotRun.** Controlled fixture cancel beats stale resume with no new effect.
