<!-- Programme project links; planned design only, no implementation claimed. -->

# Ownership

This file owns retain stable programme membership without financial effect.

# Does not own

This file does not own counting same project twice.

# Invariants

Direct portfolio plus programme path does not duplicate accepted project fact.

# Integration

~~~text
Approved project/ programme links
   ↓
Programme project links
   ↓
Consolidated reporting
~~~

# Scalability

Page links by original IDs.

# Determinism

Dedup evidence contribution by scoped fact, not path.

# Resource safety

Membership is not funding authority.

# Errors

MembershipUnknown.

# Serialization

Keep every link plus deduped fact refs.

# Testing

**Proposed; NotRun.** Dual membership yields one contribution.
