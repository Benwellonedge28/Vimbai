<!-- Pin purchase line price; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve approved price basis and currency for accepted evidence.

# Does not own

This file does not own Price publication or liability recognition.

# Invariants

Accepted nine at USD2.50 supports22.50 only

# Integration

~~~text
Frozen order terms and quality fact
   ↓
Pin purchase line price
   ↓
Match comparator
~~~

# Scalability

Group by exact edition and Book

# Determinism

Replay uses accepted price revision

# Resource safety

Reject incompatible currency or unit before evaluating tolerance

# Errors

Missing basis differs from discrepancy

# Serialization

Exact Money, currency, quantity and source revision

# Testing

**Proposed; NotRun.** USD25 bill gives2.50 supported variance
