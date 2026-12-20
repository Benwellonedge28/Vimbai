<!-- Asset ownership evidence distinct from use; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying a scoped ownership reference against an asset identity.

# Does not own

This file does not own land/title registration, lease approval or ledger posting.

# Invariants

Do not infer ownership from possession or a displayed serial. Ownership qualifying an asset must bind its identity, effective term and owner-issued record.

# Integration

~~~text
Asset candidate and qualified title evidence
   ↓
Asset ownership evidence distinct from use
   ↓
Asset register
~~~

# Scalability

Page claims by stable asset and Book.

# Determinism

Freeze source edition and scope at assessment.

# Resource safety

Do not disclose title details outside the authorized asset view.

# Errors

OwnershipUnknown, ScopeMismatch and EvidenceConflict differ.

# Serialization

Store ownership kind and source ref separately from custody and lease references.

# Testing

**Proposed; NotRun.** Leased and owned assets share serial display text; only the named owned asset qualifies under title evidence.
