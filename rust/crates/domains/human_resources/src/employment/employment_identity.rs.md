<!-- Employment identity scoped history; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain stable employment identity across role revisions.

# Does not own

This file does not own creating identity accounts or merging workers.

# Invariants

Reassignment updates effective role range, never overwrites employment origin or joins equal names.

# Integration

~~~text
Existing scoped employment and qualified reassignment
   ↓
Employment identity scoped history
   ↓
Employment timeline
~~~

# Scalability

Index by Book and original employment ID.

# Determinism

Keep intentional new employment separate from role change.

# Resource safety

Avoid cross-scope worker lookup on display name.

# Errors

EmploymentNotFound, ScopeMismatch.

# Serialization

Persist original ID and independent linked editions.

# Testing

**Proposed; NotRun.** Reassign one worker; old history and other Book untouched.
