# SECURITY

**Proposed / NotRun.** [Named master path, line 206](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/DATA-DESIGN.md#L206); pinned Git blob 3954afae3dfa0ec3d998442f2088493bb88f3233. [Reconciled owner design](DATA-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Apply current independent protective/disclosure scope at intake, transformation and release; preserve provenance without exposing raw sensitive material in errors.

## Ownership and preservation

Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Revoke one projected field after staging and expect no ordinary published output, no raw diagnostic and no fallback to wider source scope.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Derived-data release checks current recipient scope

### Ownership

This file owns release-time protection of derived content, indexes and export metadata.

### Does not own

This file does not own deciding entitlement, authorizing foreign disclosures or editing source records.

### Invariants

Staged data artifacts do not authorize retrieval. Recheck exact recipient and requested scope on export and cache read; if revoked, suppress title, row count and existence as well as content. Retain only independently authorized minimal audit evidence.

### Integration

~~~text
Staged data artifact and current protective decision
   ↓
Derived-data release checks current recipient scope
   ↓
Data export and scoped audit
~~~

### Scalability

Recheck paged continuation; handle stale cache keys without widening scope.

### Determinism

Bind generation and current recipient decision.

### Resource safety

Avoid metadata leakage; no actual sending or release in fixtures.

### Errors

ReleaseScopeDenied, StaleRecipientDecision, ArtifactNotQualified.

### Serialization

Opaque artifact/protection references and permitted minimal metadata.

### Testing

**Proposed; NotRun.** Revoke recipient after generation; no title, count, content or existence is exposed by cache, export or continuation.
