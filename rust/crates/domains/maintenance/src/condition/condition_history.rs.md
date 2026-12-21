<!-- Read earlier and corrected observations at fixed cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns Read earlier and corrected observations at fixed cuts.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Late correction cannot overwrite raw past display evidence

# Integration

~~~text
Original report and successor refs
   ↓
Read earlier and corrected observations at fixed cuts
   ↓
Maintenance audit
~~~

# Scalability

Index or page qualified condition history by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for condition history; replay itself creates no new effect

# Resource safety

Filter condition history by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched condition history evidence cannot substantiate a qualified result

# Serialization

Typed Book and condition history identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Earlier and later report cuts show their respective versions
