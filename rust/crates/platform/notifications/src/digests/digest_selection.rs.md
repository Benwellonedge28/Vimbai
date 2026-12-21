<!-- Interrupted digest selection rechecks current access; planned design only, no implementation claimed. -->

# Ownership

This file owns eligible digest content for the original occurrence.

# Does not own

This file does not own creating schedule occurrence, dispatching, granting resource access.

# Invariants

Before rendering resumed digest requalify each unissued item with current recipient access; no duplicate occurrence. Revoked items and identifying metadata are excluded, even if earlier selection included them.

# Integration

~~~text
Pinned digest occurrence and scoped candidates
   ↓
Interrupted digest selection rechecks current access
   ↓
Digest renderer and review
~~~

# Scalability

Page frozen window candidates under current rules.

# Determinism

Pin original window plus selection authorization edition.

# Resource safety

Do not retain unauthorized payload or reveal title.

# Errors

EligibilityUnavailable, ItemRevoked, OccurrenceConflict.

# Serialization

Occurrence/window, qualified item refs and authority revision.

# Testing

**Proposed; NotRun.** Resume same interrupted digest after source permission revoked; no source title appears and no second occurrence.
