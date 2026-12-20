<!-- Sales contract: price snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin exact price basis and applied parts.

# Does not own

This file does not own Catalogue current pricing.

# Invariants

Published successor pricing cannot alter earlier accepted snapshot

# Integration

~~~text
Catalogue revision and approved price basis
   ↓
Sales contract: price snapshot
   ↓
Quotation and order conversion
~~~

# Scalability

Process keyed lines with snapshot revision

# Determinism

Carry exact amounts and discount allocation

# Resource safety

No implicit binary float conversion

# Errors

Unknown currency basis blocks

# Serialization

Money, currency, line ID and edition

# Testing

**Proposed; NotRun.** USD0.01 and0.02 preserved across replay
