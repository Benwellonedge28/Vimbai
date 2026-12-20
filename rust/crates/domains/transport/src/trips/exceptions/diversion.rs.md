<!-- Record externally reported deviation, not advice or route commands; planned design only, no implementation claimed. -->

# Ownership

This file owns Record externally reported deviation, not advice or route commands.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

A changed observation must not rewrite plan or generate path

# Integration

~~~text
Qualified later carrier report
   ↓
Record externally reported deviation, not advice or route commands
   ↓
Audit timeline
~~~

# Scalability

Page scoped diversion evidence at a fixed cut with configured work limits

# Determinism

Pin diversion identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any diversion metadata; Safe Rust only

# Errors

Absent or incompatible diversion evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed diversion quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Planned original B retained after revised external report
