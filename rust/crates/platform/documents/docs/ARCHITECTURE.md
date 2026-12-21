# Architecture

**Contract:** TRUST4-DO-02 · **Owner lane:** Documents · **Status:** Proposed; runtime verification NotRun.

**Source:** [58. Documentation architecture, line 2091](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2091). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Resolve scoped command, exact document revision and registered descriptor before coordinating content and storage. Books attaches references; Accounting owns posting.

## Authority and compatibility

Documents owns immutable document revisions and rendition/issuance decisions; Security decides protected authorizations, Books owns Book identity and attachment context.

Preserve original bytes, exact labels and qualifier provenance; do not silently upgrade historic claims.

## Failure and recovery contract

DocumentAuthorityAmbiguous prevents publishing.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-DO-02-A1)

Equal external IDs in two Books are independently scoped and cannot resolve by label alone.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns documents ownership and integration boundaries.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 031fe8b2440d7319a29a335a7d21b74941cedac0): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Separate store, bytes, versions, render derivatives, review metadata and disclosure receipt from downstream Accounting and Payments.

Observed pinned source `rust/crates/platform/documents/src/lib.rs:9` (`pub mod documents;`): Document library exposes a single document module in the current root.

Reconciliation rule: An owner-local document descriptor and an external linked record retain different identities; library composition does not establish ownership of linked business facts.

# Integration

```text
authorized source, page or recognition evidence
   ↓
documents ownership and integration boundaries
   ↓
qualified document, review or downstream consumers
```

# Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Synthetic document D links unrelated record R; retrieving D returns reference R and does not replace R with the document.

Proposed acceptance IDs DOX06, DOX12, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
