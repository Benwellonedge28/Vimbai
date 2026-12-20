<!-- Sales contract: approval reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Embed approval proof link.

# Does not own

This file does not own Workflow authority.

# Invariants

Proof must identify exact order digest and action

# Integration

~~~text
Workflow decision and order scope
   ↓
Sales contract: approval reference
   ↓
Order admission
~~~

# Scalability

Resolve proof by owner operation ID

# Determinism

Digest covers quantities and currency

# Resource safety

No cached approve on revocation

# Errors

Stale and missing proof distinct

# Serialization

ApprovalRef and proof revision

# Testing

**Proposed; NotRun.** Old approval for four fails after change to five
