<!-- Credential-supported role eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify worker eligibility against requirements.

# Does not own

This file does not own issuing credentials or assigning role.

# Invariants

Course completion does not satisfy independent unexpired role credential.

# Integration

~~~text
Training evidence and verified credential owner record
   ↓
Credential-supported role eligibility
   ↓
Role match review
~~~

# Scalability

Page credential scopes securely.

# Determinism

Pin role requirement revision and validity cut.

# Resource safety

Do not disclose unrelated credential details.

# Errors

CredentialMissing and ExpiredCredential.

# Serialization

Keep qualification proof reference or typed gap.

# Testing

**Proposed; NotRun.** Course-only remains ineligible until qualified evidence.
