<!-- Original-operation capture recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns cost run receipt routing by original identity.

# Does not own

This file does not own authority renewal or posting.

# Invariants

Exact replay returns same receipt; changed payload or revoked writer cannot finalize offline provisional input

# Integration

~~~text
Protected cost capture request
   ↓
Original-operation capture recovery
   ↓
Cost runtime and caller recovery
~~~

# Scalability

indexed original op lookup with bounded retries

# Determinism

bind input and expected source revision

# Resource safety

never issue new effect solely after lost response

# Errors

ReplayConflict, GrantRevoked

# Serialization

opaque run ID and owner receipt reference

# Testing

**Proposed; NotRun.** Lost ACK returns original receipt; altered payload conflicts; revoked writer cannot finalize.
