<!-- Non-effect forecast valuation context; planned design only, no implementation claimed. -->

# Ownership

This file owns binding source basket to optional qualified reporting quote.

# Does not own

This file does not own price discovery, actual cash or posting.

# Invariants

Native legs remain intact; only approved pair, as-of and orientation permit a consolidated projection.

# Integration

~~~text
Common currency and qualified quote sources
   ↓
Non-effect forecast valuation context
   ↓
Budget projection
~~~

# Scalability

Index quote by pair and cutoff per snapshot.

# Determinism

Pin quote revision, exact ratio and rounding policy.

# Resource safety

Never use implicit parity or mutate native legs.

# Errors

QuoteUnavailable, InvalidPair.

# Serialization

Encode native values and projected value with explicit quote evidence.

# Testing

**Proposed; NotRun.** USD100 + EUR100 remains basket; 1.20 USD/EUR gives projected USD220 only.
