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


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/agreement.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:519](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L519).

Inert owner-local facade preserves original agreement, clause, document revision and supplied review/effect evidence references independently. Import changes no financial or authority state. Exact direct Rust planned child contracts: agreement_registry.rs, agreement_definition.rs, agreement_reference.rs, agreement_version.rs, agreement_status.rs, agreement_summary.rs, formation/mod.rs, clauses/mod.rs, amendments/mod.rs, interpretation/mod.rs, documents/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/agreement/agreement_definition.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_reference.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_registry.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_status.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_summary.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_version.rs.md`, `rust/crates/domains/partnerships/src/agreement/amendments/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/clauses/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/documents/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/formation/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/interpretation/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p01`. Proposed isolated fixture (NotRun): Two mock agreement records have same name but distinct edition IDs and one only proposed status. Reader preserves recorded metadata, no legal decision or adoption.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the agreement module surface contract for Partnerships `agreement`. The planned target `src/agreement/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 519.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. Expose the mapped local interfaces: `agreement_definition.rs`, `agreement_reference.rs`, `agreement_registry.rs`, `agreement_status.rs`, `agreement_summary.rs`, `agreement_version.rs`, `amendments/`, `clauses/`, `documents/`, `formation/`, `interpretation/`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](agreement.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
accepted agreement edition and verified party roles
   ↓
agreement module surface
   ↓
partnership registry and authority review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible agreement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P01](../PARTNERSHIPS-ACCEPTANCE-165.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
