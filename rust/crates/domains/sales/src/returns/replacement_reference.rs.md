<!-- Sales contract: replacement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Link successor commercial order.

# Does not own

This file does not own Stock issue and cash settlement.

# Invariants

Replacement never rewrites original line or consumes eligibility twice

# Integration

~~~text
Approved replacement intent and original disposition
   ↓
Sales contract: replacement reference
   ↓
Order correlation view
~~~

# Scalability

Index original and successor IDs

# Determinism

Deterministic original lineage

# Resource safety

Block emit for stale request

# Errors

Mismatched product or scope requires review

# Serialization

Original return ref and successor order ref

# Testing

**Proposed; NotRun.** Replacement order remains separate from note and refund
