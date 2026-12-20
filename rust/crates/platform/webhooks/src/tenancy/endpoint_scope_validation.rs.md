<!-- Webhook scope qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking registered endpoint revision against the event’s approved Book.

# Does not own

This file does not own making publication decisions or sending data.

# Invariants

Matching event names do not qualify different Books; reject before rendering.

# Integration

~~~text
Scoped event and approved endpoint revision
   ↓
Webhook scope qualification
   ↓
Webhook plan
~~~

# Scalability

Lookup exact Book and version.

# Determinism

Bind event, endpoint and authorization revisions.

# Resource safety

Withhold protected fields on failed qualification.

# Errors

WrongBook, StaleApproval and ScopeUnknown fail closed.

# Serialization

Store scoped endpoint ref, not private address.

# Testing

**Proposed; NotRun.** Book A endpoint is ineligible for same-named Book B event; zero renderer or network calls.
