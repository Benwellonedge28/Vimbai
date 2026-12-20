<!-- Original asset change identity; planned design only, no implementation claimed. -->

# Ownership

This file owns checking scope and semantic revision on retries of asset changes.

# Does not own

This file does not own booking a fresh effect or independently proving journal commit.

# Invariants

Same scoped ID and equivalent intent returns original asset result; differing intent is conflict.

# Integration

~~~text
Scoped asset operation and durable outcome store
   ↓
Original asset change identity
   ↓
Asset application and restart
~~~

# Scalability

Use exact indexed keys, budgeted per request.

# Determinism

Pin stable scoped identity and durable candidate revision.

# Resource safety

Do not mint new operation for uncertain commit.

# Errors

DuplicateConflict and OutcomeUnknown differ from replay.

# Serialization

Record original operation, intent edition and owner result reference.

# Testing

**Proposed; NotRun.** Retry after lost reply to one committed asset change; issue no second effect.
