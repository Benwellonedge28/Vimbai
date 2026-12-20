<!-- Original action receipt lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving a qualified owner receipt against original scoped operation.

# Does not own

This file does not own repeat execution or stale-worker update.

# Invariants

Replacement worker reuses original ID and may only update state under current ownership epoch.

# Integration

~~~text
Durable original intent and owner lookup
   ↓
Original action receipt lookup
   ↓
Attempt reconciliation
~~~

# Scalability

Index by immutable operation under bounded budget.

# Determinism

Pin identity, scope and owner edition.

# Resource safety

Do not expose cross-scope receipt existence.

# Errors

MissingReceipt and Conflict remain unknown until qualified.

# Serialization

Persist operation/receipt refs independently from worker epoch.

# Testing

**Proposed; NotRun.** Loss after durable response is recovered without repeating the action.
