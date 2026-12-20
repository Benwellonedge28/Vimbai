<!-- Independent issuer proof for qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns retain scoped evidence for current credential and authority.

# Does not own

This file does not own making profession or competency determination.

# Invariants

Without independently qualified unexpired evidence no role-qualification result, regardless of course record.

# Integration

~~~text
Credential issuer proof and role requirement version
   ↓
Independent issuer proof for qualification
   ↓
Authorized roster review
~~~

# Scalability

Resolve only required private credential refs.

# Determinism

Pin expected period and scope.

# Resource safety

No deployment/eligibility effect from document label alone.

# Errors

IssuerProofMissing.

# Serialization

Record opaque evidence refs and validity cut.

# Testing

**Proposed; NotRun.** Training evidence provided alone: qualifier reports missing owner proof.
