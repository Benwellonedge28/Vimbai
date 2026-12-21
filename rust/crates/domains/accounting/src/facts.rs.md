# facts.rs design contract

**Contract:** TRUST6-029 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/facts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep typed observations separate from derived assertions and require exact unit, source revision and dates in evidence.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingFactProvenanceMissing blocks authoritative use. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-029-A1

Balanced input without required source revision still cannot be proposed as qualified. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reject ambiguous chart account evidence

### Ownership

This file owns Scoped externally interpretable accounting fact.

### Does not own

This file does not own Granting chart authority or moving cash.

### Invariants

Exact owner chart lookup refuses zero or multiple matches. Equal amount under wrong account identity is not the same fact.

### Integration

~~~text
Approved Book-specific source
   ↓
Reject ambiguous chart account evidence
   ↓
Ledger Services and reporting
~~~

### Scalability

Page scoped candidate accounts.

### Determinism

Pin account mapping revision.

### Resource safety

No guessed choice.

### Errors

AmbiguousAccount, MissingAccount.

### Serialization

Fact, resolved owner account and original receipt.

### Testing

**Proposed; NotRun.** Configured backend refuses equal balances with wrong account IDs.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/facts.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 595; direct owner-local child documentation verified: economic_event.rs, business_fact.rs, source.rs, provenance.rs, lifecycle.rs, validation.rs, classification.rs, duplicate_detection.rs, corrections.rs, types/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Accounting fact catalogue retains distinct supplied fact kind, original scoped source and recorded evidence quality separate from posting.

Proposed acceptance (NotRun): Two fact records share amount, one a purchase observation and other accepted inventory evidence with distinct IDs; root retains separate fact types and does not post invoice.

Named existing case: `ACC102-02` (NotRun).

### Ownership

This file owns the `facts/mod` Accounting contract for the consumer-neutral recognition workflow. Planned source: `rust/crates/domains/accounting/src/facts/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose reusable fact-to-accounting intent orchestration; no domain-specific source logic.

Group qualification: Business observation does not imply recognition or posting.

### Integration

```text
authorized source facts and approved treatment inputs
   ↓
rust/crates/domains/accounting/src/facts/mod.rs
   ↓
consumer-neutral recognition workflow
```

Logical roles: FactEdition, Decision, ExactValue, ReceiptRef. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `facts` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry FactEdition, Decision, ExactValue, ReceiptRef with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC102-02 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
