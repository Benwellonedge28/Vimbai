<!-- Reserved-matter consent distinct from voting; planned design only, no implementation claimed. -->

# Ownership

This file owns binding separately conferred consent rights to scoped subjects and record-date editions.

# Does not own

This file does not own exercising consent or issuing grants.

# Invariants

No ordinary vote does not imply no reserved-matter consent; stale authority cannot qualify a new exercise.

# Integration

~~~text
Qualified consent reference and scope
   ↓
Reserved-matter consent distinct from voting
   ↓
Governance eligibility review
~~~

# Scalability

Index by matter and holder.

# Determinism

Pin record-date policy and authority edition.

# Resource safety

Hide uninterpretable entitlements outside authorized scope.

# Errors

RightAbsent and EvidenceStale differ.

# Serialization

Store matter, scope, record date and qualified consent ref separately from voting.

# Testing

**Proposed; NotRun.** Nonvoting interest retains independently evidenced reserved-matter entitlement until a new action cannot qualify current proof.
