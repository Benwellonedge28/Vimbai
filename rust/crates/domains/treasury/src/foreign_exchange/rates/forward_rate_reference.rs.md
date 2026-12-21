<!-- Forward rate reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Forward rate reference read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Forward rate reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
Original scoped, time-stamped position/forecast evidence
   ↓
Forward rate reference
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge. Additional module case: Forward rate reference: Remove the FX quote while retaining the original USD and EUR rows. Expected: Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Forward rate reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. No independently authoritative financial effect is emitted.
