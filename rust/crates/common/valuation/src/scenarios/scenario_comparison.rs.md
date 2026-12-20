<!-- Scenario outcome comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns representing comparable advisory case outputs and sensitivity.

# Does not own

This file does not own making actual investments or recognizing a journal.

# Invariants

Only comparable declared units and basis can be compared. Difference of estimates is not a realized gain or loss.

# Integration

~~~text
Qualified candidate scenario values
   ↓
Scenario outcome comparison
   ↓
Advisory comparison reader
~~~

# Scalability

Compare approved scenarios by exact keys.

# Determinism

Freeze observation and assumption editions.

# Resource safety

No external effect or patch to owner records on comparison.

# Errors

UnqualifiedEstimate and IncomparableBasis differ.

# Serialization

Serialize scenario refs, comparable state and exact estimate delta.

# Testing

**Proposed; NotRun.** USD80 downside versus USD100 base yields estimate difference USD−20, with no transaction effect.
