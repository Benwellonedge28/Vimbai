<!-- Review changed admin profile effects; planned design only, no implementation claimed. -->

# Ownership

This file owns verify accountability records preserved through profile transition.

# Does not own

This file does not own assigning authority or altering economic results.

# Invariants

Small to enterprise should retain stable IDs, historic appointments and existing denial outcomes.

# Integration

~~~text
Existing identity, profile proposal and signed assignment records
   ↓
Review changed admin profile effects
   ↓
Profile review
~~~

# Scalability

Check scoped invariants with bounded pages.

# Determinism

Pin earlier and later profiles/authority cuts.

# Resource safety

No extra privilege from profile similarity.

# Errors

RoleInvariantMismatch.

# Serialization

Keep snapshot refs and compared outcome scope.

# Testing

**Proposed; NotRun.** Switch profile and check unsupported command still refused.
