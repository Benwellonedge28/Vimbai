<!-- Sales contract: conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve quote-to-order correlation.

# Does not own

This file does not own Order issue or stock reservation proof.

# Invariants

One accepted revision maps to one authorized conversion result

# Integration

~~~text
Exact acceptance receipt
   ↓
Sales contract: conversion
   ↓
Order proposal
~~~

# Scalability

Index by source acceptance ID

# Determinism

Original operation result stable across timeout

# Resource safety

Verify current read grant on replay

# Errors

Changed destination intent rejects

# Serialization

Conversion receipt and source revision

# Testing

**Proposed; NotRun.** Duplicate V1 conversion yields same proposed order
