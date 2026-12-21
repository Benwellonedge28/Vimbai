<!-- Credential validity interval; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify independently attested credential as-of exact effective time.

# Does not own

This file does not own renewing or granting a role.

# Invariants

Internal completion never renews a missing or expired credential.

# Integration

~~~text
Verified credential owner record and role as-of date
   ↓
Credential validity interval
   ↓
Credential evidence gate
~~~

# Scalability

Check scoped validity windows by worker.

# Determinism

Use exact expiry cut and issuer revision.

# Resource safety

Do not assume perpetual capability.

# Errors

CredentialExpired, EvidenceMissing.

# Serialization

Keep authority record and interval separately.

# Testing

**Proposed; NotRun.** Expired certificate + completed course doesn't qualify.
