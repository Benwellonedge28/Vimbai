<!-- Versioned requirement binding; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve assignment interpretation by approved role revision.

# Does not own

This file does not own altering historical qualifications or pay.

# Invariants

Changed sector profile cannot reinterpret old assignment; new missing credential prompts review only.

# Integration

~~~text
Assignment revision and role requirement edition
   ↓
Versioned requirement binding
   ↓
Eligibility-aware history
~~~

# Scalability

Page immutable historical editions.

# Determinism

Pin required credential policy per assignment cut.

# Resource safety

No silent fallback or retroactive effects.

# Errors

RequirementRevisionMismatch and EligibilityPending.

# Serialization

Store effective assignment and policy refs.

# Testing

**Proposed; NotRun.** Change profile revision and confirm old interpretation unchanged.
