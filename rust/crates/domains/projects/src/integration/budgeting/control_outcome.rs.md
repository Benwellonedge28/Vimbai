<!-- Budget control result recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns retain accepted, uncertain and unapplied Budgeting result.

# Does not own

This file does not own mutating budget aggregate.

# Invariants

Transaction row with unresolved aggregate is not a confirmed materialized result and does not justify re-submission.

# Integration

~~~text
Original control request and Budgeting owner readback
   ↓
Budget control result recovery
   ↓
Project budget view
~~~

# Scalability

Index scoped original requests.

# Determinism

Reconcile same ID and approval edition.

# Resource safety

Pending unknown remains without new budget command.

# Errors

MaterializationUnverified.

# Serialization

Store transaction and aggregate proof independently.

# Testing

**Proposed; NotRun.** Inject failure after Budgeting row but before aggregate; no duplicate effect.
