<!-- External work observation criteria; planned design only, no implementation claimed. -->

# Ownership

This file owns approved administrative handoff evidence constraints.

# Does not own

This file does not own vendor payments and external dispatch.

# Invariants

Contractor confirmation does not certify returned or accepted stock.

# Integration

~~~text
Qualified contractor record
   ↓
External work observation criteria
   ↓
Operational reviewer
~~~

# Scalability

Stream per-line acknowledged references.

# Determinism

Preserve qualifiers by effective cut.

# Resource safety

Do not fill missing units from invoice amount.

# Errors

UnmatchedHandoff, EvidenceMissing.

# Serialization

Keep sent, acknowledged, accepted and received separately.

# Testing

**Proposed; NotRun.** Eight sent, six acknowledged and three accepted leaves difference explicit.
