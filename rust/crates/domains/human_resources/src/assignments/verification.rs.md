<!-- Assignment policy-epoch verification; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify role constraint for exact assignment edition.

# Does not own

This file does not own revoking historic roles or applying sector change.

# Invariants

New profile won't reinterpret old assignment; unknown requested credential prompts review.

# Integration

~~~text
Approved assignment and versioned profile rules
   ↓
Assignment policy-epoch verification
   ↓
Role review boundary
~~~

# Scalability

Batch scoped rule checks.

# Determinism

Pin rules by assignment effective era.

# Resource safety

No current-profile coercion of historic data.

# Errors

EligibilityUnverified, PolicyMismatch.

# Serialization

Store applicable revision and decision cause.

# Testing

**Proposed; NotRun.** Change profile; original historical result unchanged.
