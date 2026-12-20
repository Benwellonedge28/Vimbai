# agreement.rs design contract

**Contract:** TRUST9-063 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/agreement.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin exact scoped agreement version and effective interval plus governing approval. Parsed bytes alone do not authorize use.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipAgreementUnapproved leaves allocations nonoperative. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-063-A1

Historic ratio may be shown for prior cut but cannot govern a later approved period automatically. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Capital commitments and verified contributions

### Ownership

This file owns partner terms and explanatory capital classifications.

### Does not own

This file does not own payment observation, partner-loan recognition or Book grants.

### Invariants

Legacy add_partner adjusts capital from supplied contribution. A protected agreement projection distinguishes commitment, qualified capital applied, outstanding commitment, and partner lending. Only allowed capital-class evidence for the exact partner and currency reduces outstanding; a loan, excess receipt or pending observation does not. Membership grants remain independent.

### Integration

~~~text
Agreement edition and authorized contribution evidence
   ↓
Capital commitments and verified contributions
   ↓
Capital reporting and Accounting interpretation
~~~

### Scalability

Page scoped applications and commitments independently with a common cutoff.

### Determinism

Freeze partner identity, capacity classification, agreement edition and individual application IDs.

### Resource safety

Use exact Money, scoped evidence reads and immutable correction lineage.

### Errors

CapitalEvidenceMissing, ContributionAlreadyApplied, ClassificationMismatch.

### Serialization

Partner/commitment/application identifiers, exact amount/currency and contribution class.

### Testing

**Proposed; NotRun.** USD 100 committed, USD 60 qualified as capital, USD 20 separately classified loan leaves USD 40 outstanding. Retry preserves the USD 60 applied amount.
