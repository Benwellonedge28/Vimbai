<!-- Review independent appointment proofs; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact subject, terms and downstream outcome receipt type.

# Does not own

This file does not own running Payroll or creating employment directly.

# Invariants

Appointment proof cannot stand in for payment, account or posted journal; independently attest each requested outcome.

# Integration

~~~text
Appointment ID, authority cut and optional owner refs
   ↓
Review independent appointment proofs
   ↓
Appointment assurance
~~~

# Scalability

Validate referenced proofs with scoped limits.

# Determinism

Match subject and revision per owner.

# Resource safety

No substitute generic success response.

# Errors

OutcomeProofMissing, SubjectMismatch.

# Serialization

Persist individual proof qualification reasons.

# Testing

**Proposed; NotRun.** With only an appointment receipt, downstream states remain unverified.
