<!-- Allegation not adjudication; planned design only, no implementation claimed. -->

# Ownership

This file owns record authorized case allegation reference.

# Does not own

This file does not own adverse action, pay change or finding.

# Invariants

Pending independent review creates no worker status or pay change; unauthorized manager sees no title.

# Integration

~~~text
Scoped allegation notice and private case authorization
   ↓
Allegation not adjudication
   ↓
Independent review queue
~~~

# Scalability

Use bounded case listing with permission filtering.

# Determinism

Bind original allegation and recorded timestamp.

# Resource safety

Suppress existence leaks through counts and errors.

# Errors

NotAuthorized and ReviewPending.

# Serialization

Store private allegation ref and independent workflow stage.

# Testing

**Proposed; NotRun.** Filing leaves worker status/pay unchanged; unauthorized list empty.
