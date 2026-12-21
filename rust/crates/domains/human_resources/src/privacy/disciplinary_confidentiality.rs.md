<!-- Case disclosure minimization; planned design only, no implementation claimed. -->

# Ownership

This file owns enforce authorized case projections.

# Does not own

This file does not own deciding merits or changing employment.

# Invariants

Unauthorized manager sees no title/facts while allegation remains pending.

# Integration

~~~text
Scoped case facts and current view grants
   ↓
Case disclosure minimization
   ↓
Case read gate
~~~

# Scalability

Filter before paging and counting results.

# Determinism

Recheck current grant at read cut.

# Resource safety

Withhold existence metadata on denied scope.

# Errors

NoAuthorizedView distinct from missing review evidence internally.

# Serialization

Serialize only allowed case fields with opaque IDs.

# Testing

**Proposed; NotRun.** Unauthorized manager cannot infer case from title or counts.
