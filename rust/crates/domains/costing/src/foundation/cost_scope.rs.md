<!-- Scope and receipt qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns source and object scope binding.

# Does not own

This file does not own owning receipt issuance or principal authority.

# Invariants

Check source permission and evidence independently; amount equality is never a scope crosswalk

# Integration

~~~text
Owner-qualified evidence and access policy
   ↓
Scope and receipt qualification
   ↓
Cost admission
~~~

# Scalability

use indexed scope keys before source details

# Determinism

pin permission epoch and source cut

# Resource safety

deny without disclosing foreign source existence

# Errors

WrongScope, ReceiptMissing

# Serialization

scope keys and explicit evidence class

# Testing

**Proposed; NotRun.** Same amount on a different object plus missing receipt fails confirmation.
