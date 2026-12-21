<!-- Qualify specialist reference in audit engagement / participants; planned design only, no implementation claimed. -->

# Ownership

This file owns specialist reference administrative evidence status, stable source links and retained decisions in audit engagement / participants.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Specialist reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped engagement / participants source references
   ↓
Qualify specialist reference in audit engagement / participants
   ↓
Authorized audit engagement / participants reviewer
~~~

# Scalability

Page by the stable specialist reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior specialist reference readback state unchanged. Never infer a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 A, verify the exact specialist reference evidence and independent status. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history.
