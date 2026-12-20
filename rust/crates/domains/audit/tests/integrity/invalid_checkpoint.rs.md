<!-- Qualify invalid checkpoint in audit tests / integrity; planned design only, no implementation claimed. -->

# Ownership

This file owns invalid checkpoint administrative evidence status, stable source links and retained decisions in audit tests / integrity.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Use established verified providers only. Keep check results for bytes, current authority, history coverage and original source evidence independent. Unavailable checkpoints yield NotVerified, not a claim about protections or underlying algorithms. Use synthetic, scoped fixture records for invalid checkpoint. Declare exact authorized initial state, expected status and independent observed evidence. No live provider, network target, financial write or unapproved action may be part of the fixture. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped tests / integrity source references
   ↓
Qualify invalid checkpoint in audit tests / integrity
   ↓
Authorized audit tests / integrity reviewer
~~~

# Scalability

Page by the stable invalid checkpoint identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior invalid checkpoint readback state unchanged. Never infer a pass.

# Serialization

Version `EnvelopeEdition`, `Scope`, `SubjectRef`, `Revision`, `CoverageRange`, `CheckpointRef`, `VerifierOutcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 J, verify the exact invalid checkpoint evidence and independent status. Use a synthetic timeline of 12 required entries with only 11 present. Eleven valid integrity results still produce incomplete verification. A complete snapshot from a different scope never satisfies the original request.
