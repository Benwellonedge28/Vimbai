<!-- Verified programme delivery versus target; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying programme outcomes recorded by responsible evidence owners.

# Does not own

This file does not own registering beneficiaries, setting goals or confirming legal obligations.

# Invariants

Target count, registrations and verified deliveries are separately attributed. Deleting access does not delete otherwise authorized aggregate history.

# Integration

~~~text
Programme plan, registration counts and delivery proof
   ↓
Verified programme delivery versus target
   ↓
Scoped delivery coverage and aggregates
~~~

# Scalability

Page independently qualified deliveries by programme and revision.

# Determinism

Pin cohort definition, date and evidence freshness.

# Resource safety

Revalidate any participant identity export and withhold on denial.

# Errors

UnverifiedDelivery and RevokedAudience differ.

# Serialization

Store planned, registered and verified counts with separate provenance.

# Testing

**Proposed; NotRun.** 100 planned, 70 registered and 50 verified remain three counts; identity export stops after revocation.
