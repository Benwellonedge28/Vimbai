<!-- Sales contract: condition evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry buyer item condition evidence.

# Does not own

This file does not own Inventory disposition and refund approval.

# Invariants

Condition recorded is not permission to restock

# Integration

~~~text
Inspection proof and original sale line
   ↓
Sales contract: condition evidence
   ↓
Returns assessment
~~~

# Scalability

Page by serial or eligible lot record

# Determinism

Freeze observed date and proof rev

# Resource safety

Avoid leaking customer private details

# Errors

Unresolved unit condition does not change status

# Serialization

Condition code and qualified source

# Testing

**Proposed; NotRun.** Returned one of two and pending restock
