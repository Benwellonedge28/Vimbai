<!-- Preserve original settlement evidence identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable historical reference.

# Does not own

This file does not own Legal advice, actual filing or authority communication, payment execution, journal mutation or determining live rates.

# Invariants

No creating fresh money movements on retry.

# Integration

~~~text
Independent observed amount and scoped original refs
   ↓
Preserve original settlement evidence identifiers
   ↓
Authorized synthetic and historical administrative evidence consumers
~~~

# Scalability

Page covered scoped source records under one named original cut.

# Determinism

Pin effective context, original identity, native Money and proof status.

# Resource safety

Treat partial and revoked scope as unqualified; no new protected effects.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Preserve exact owner references and distinct observation, assessed, accepted, applied and posted evidence.

# Testing

**Proposed; NotRun.** A verified USD 6 payment against USD 10 due is unapplied and does not reduce outstanding yet. Once applied to correct obligation, USD 4 remains. Replaying original application changes nothing.
