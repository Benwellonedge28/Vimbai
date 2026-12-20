# PORTABILITY

**Batch 076 implementation handoff reconciliation.** Separate scoped export/read-only open from full Book portability, device enrollment and ownership transfer; per-request output needs explicit authority. See [operation contracts](../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Carry exact Book identity, history references, admitted format and encrypted custody under separate release and import authorization. Treat export, verified restore and writable promotion as different milestones.

## Acceptance and stop condition

An imported copy with valid bytes but missing current authority remains staged or read-only where separately allowed. No silent ownership transfer or split-brain writer.


## Portability verifies full staged contents before import

### Ownership

This file owns scope and completeness of portable Book staging.

### Does not own

This file does not own file-release authorization, access grants, or enabling a writer.

### Invariants

Distinguish metadata match from actual completeness. Verify the declared allowlisted artifacts and exact length/checksum for every staged component after durable readback; missing content never enters the active Book. Stage import privately, revalidate live scope and preserve original data until owner admission independently succeeds.

### Integration

~~~text
Authorized archive manifest and staged bytes
   ↓
Portability verifies full staged contents before import
   ↓
Books import and separate authority admission
~~~

### Scalability

Stream large package contents without assuming a header establishes coverage; resume by missing ranges.

### Determinism

Pin exact archive, edition and destination Book identity so ranges from different exports cannot mix.

### Resource safety

Avoid exposing contents before destination authority and retain original Book untouched on interrupted staging.

### Errors

PackageIncomplete, ComponentMismatch, DestinationUnqualified.

### Serialization

Artifact/component IDs, range coverage, verified byte digest and import-only state.

### Testing

**Proposed; NotRun.** Drop last package item but retain manifest metadata. Refuse import and grants; when missing item arrives verify all contents against the same edition.
