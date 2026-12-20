<!-- Bind qualified funding; planned design only, no implementation claimed. -->

# Ownership

This file owns Attach durable owner reference to a scoped plan or award context.

# Does not own

This file does not own Budget mutation or payable creation.

# Invariants

A reservation receipt alone proves neither fulfilment nor liability

# Integration

~~~text
Budgeting authority
   ↓
Bind qualified funding
   ↓
Procurement plan view
~~~

# Scalability

Read by scoped receipt IDs

# Determinism

Cut and revision travel together

# Resource safety

Do not leak other budget keys

# Errors

Unavailable funding remains unknown

# Serialization

Scoped receipt ID, cut, kind

# Testing

**Proposed; NotRun.** Approved award and reservation but no inventory or payable state
