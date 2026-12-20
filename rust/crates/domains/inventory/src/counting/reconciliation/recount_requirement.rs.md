<!-- Decision whether a variance needs independent recount; planned design only, no implementation claimed. -->

# Ownership

This file owns decision whether a variance needs independent recount.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Recount result is separately qualified not an applied movement.

# Integration

~~~text
Qualified inventory evidence for recount requirement
   ↓
Decision whether a variance needs independent recount
   ↓
Scoped counting reader
~~~

# Scalability

Read the scoped recount requirement references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing recount requirement and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing recount requirement evidence.

# Errors

MissingRecountRequirementEvidence, ScopeMismatch.

# Serialization

Encode decision whether a variance needs independent recount with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Hold minus two until scoped recount passes.
