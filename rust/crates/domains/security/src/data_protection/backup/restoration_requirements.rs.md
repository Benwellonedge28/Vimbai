# restoration_requirements.rs design contract

**Contract:** TRUST6-070 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/data_protection/backup/restoration_requirements.rs). Pinned source sampled (58692a44bf3f23dfb164db6a272f276f6b125ce1). The sample shows distinct sealed/open representations and archive-bound encoding work.

## Owned behavior

Authenticate and decode the exact selected archive, keep candidate data private and check Book scope, envelope and budgets before handing off to recovery authority. Decode is not activation.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RestoreArchiveUnqualified withholds plaintext publication and live cutover. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-070-A1

Select a different well-formed archive identity under the same request; no accepted restore or pointer change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Separate authentic source bytes from restored semantic correctness

[Review scope](../../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `58692a44bf3f23dfb164db6a272f276f6b125ce1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security authenticates; store and domain owners verify outputs

**Typed input and preconditions:** ArchiveId, expected Book key scope, Manifest, declared family list, byte budget and expected cut; pinned open authenticates, parses dump and validates manifest..

**Required result:** Retain authenticated result as one input. Qualify isolation/load/readback separately, requiring independent receipt match and epoch fencing.

**Failure/no-effect boundary:** Parsing/authenticating an archive cannot declare restored, routable or authorized.

**Acceptance cases (NotRun):**

- B110-09-A: Authentic archive whose readback omits an expected edge remains not qualified.
- B110-09-B: Exact manifest and trusted restored receipt permit staging but not automatic activation.
