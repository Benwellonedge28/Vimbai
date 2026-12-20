<!-- Project atomic effect boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify one committed revision/receipt/occurrence set.

# Does not own

This file does not own executing notifications.

# Invariants

Precommit interruption creates none; postcommit state includes all three once.

# Integration

~~~text
Stage proposal and storage outcome
   ↓
Project atomic effect boundary
   ↓
Project mutation owner
~~~

# Scalability

Scope transactions to one admission unit.

# Determinism

Use one atomic commit under expected revision.

# Resource safety

Do not confirm partial transaction as durable.

# Errors

CommitUnknown, AtomicityFailure.

# Serialization

Persist exact revision/receipt/event IDs.

# Testing

**Proposed; NotRun.** Inject failures before and after commit and compare state.
