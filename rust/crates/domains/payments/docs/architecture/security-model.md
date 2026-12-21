# security model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 88. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L2716) · Git blob 712d565882a241b062a3b357d54350560270e8d7. [Reconciled master](../../PAYMENTS-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Require separate read/record/match/resolve grants, scoped to evidence owner and current revision; never grant transfer initiation.

## Existing behavior and boundary

The pinned POS ingest endpoint stores payment method/details in an observed transaction. Distinguish POS evidence and reporting from external settlement, Accounting or Ledger outcomes. Target designs remain non-custodial and never authorize sending funds. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs#L224).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A reconciliation read grant cannot record a payment or expose hidden unrelated evidence.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/payments/docs/architecture/security-model.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/docs/architecture/security-model.md#L8).

Observed source: Pinned narrative explicitly states distinct permission classes and never transfer initiation; target remains non-custodial.

Required boundary: Maintain independent read-only reference descriptors for source observation, supplied review decision, provider observation and external settlement evidence. No catalogue import or lookup creates authority, connects to provider, performs identity or credential operations, or moves money.

**File-specific proposed acceptance (NotRun):** Two mock observation records share amount but differ original record edition and supplied review reference; read metadata distinguishes them and does not treat an observed action as authorized settlement.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns scoped authorization and provider admission.

## Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

## Invariants

Revision 57 source observation at 2187ba166dcc (blob 8fe9284fc9957d9c6b301a135b628427eb614812): Payments defines a security model.
Proposed qualified behavior: Recheck disclosure, terminal/account ownership and provider provenance. Confidential metadata is never logged or returned to unauthorized parties.

## Integration

```text
authorized document, obligation or external payment evidence
   ↓
scoped authorization and provider admission
   ↓
qualified issuing, application and reporting consumers
```

## Scalability

No semantic limit is imposed on qualified documents, evidence items or historical revisions. Apply explicit budgets and never silently truncate.

## Determinism

Pin approved revisions, units, method and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

## Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

## Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

## Testing

Proposed acceptance IDs IRX08, IRX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
