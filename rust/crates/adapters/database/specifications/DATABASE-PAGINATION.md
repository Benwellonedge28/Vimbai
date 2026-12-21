# DATABASE PAGINATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 93\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md#L3354) · Git blob 3e60708989f9e4723f9693ecc54dbff2e7c42c10. [Reconciled master](../DATABASE-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Issue opaque continuation only for one query fingerprint, exact ordered tie key, scoped cut and policy generation

## Existing behavior and boundary

The pinned PostgreSQL compatibility fixture can skip when its database is unconfigured. A skipped fixture cannot qualify this provider, and existing storage profiles must remain distinct. Restoration is a separate data qualification gate. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs#L379).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Two equal sort values with distinct IDs page once each; changing policy invalidates old token.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns bounded snapshot scans.

# Does not own

This file does not own business authorization or accounting meaning.

# Invariants

Observed pinned source `rust/crates/adapters/database/src/lib.rs:2914` (`pub fn list(&self, scope: &BookScope, limit: usize) -> Result<Vec<Value>, StoreError> {`): The store helper exposes a list operation parameterized by a caller scope and count limit.

Revision 44 source observation at 2187ba166dcc (blob 132e9d17786e78c4c21f3d90d6db731025740c55): A separate formal spec governs pagination.
Proposed protected behavior: Bind cursor to exact cut, principal, filter and ordered last key; cursor replay after revocation fails closed.

Reconciliation rule: A list result preserves declared scope, snapshot cut and coverage metadata independently of returned row count; a limited page cannot be labelled complete without evidence.

# Integration

```text
authorized storage operation or qualification input
   ↓
bounded snapshot scans
   ↓
scoped evidence consumers
```

# Scalability

No semantic limit is imposed on eligible records or revisions; apply explicit bounded work and storage budgets.

# Determinism

Pin snapshot, schema and evidence revision and canonical ordering.

# Resource safety

Use bounded Safe Rust; drop locks before external I/O.

# Errors

Distinguish refused, incomplete, unsupported, stale and unknown committed outcome.

# Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

# Testing

File-specific proposed acceptance (NotRun): Mock three records and two-row requested view; return two unique record identities and explicit incomplete coverage, with no fabricated third record.

Proposed acceptance IDs SR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]