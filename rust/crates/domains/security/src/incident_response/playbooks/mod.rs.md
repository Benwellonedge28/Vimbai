# mod.rs design contract

**Contract:** TRUST11-089 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/incident_response/playbooks/mod.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Select approved defensive playbook by exact authorized scope and verified incident class. Effect workflows separately gated.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IncidentPlaybookUnavailable no generic mutation fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-089-A1

Unrecognized playbook description yields no containment dispatch. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/incident_response/playbooks/mod.rs:12](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/incident_response/playbooks/mod.rs#L12).

Observed source: The pinned source defines the typed incident playbook representation. Static inspection is not acceptance execution, authority or an independent effect receipt.

Required boundary: Playbook catalogue preserves declared scenario category, checkpoint descriptions and external reported completion state; reference presence does not execute steps or establish confirmed incident.

**File-specific proposed acceptance (NotRun):** A synthetic readiness report references generic scenario catalogue entry without any observed checkpoint results. Keep NotRun with no playbook execution.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns declared module wiring and exports in [`rust/crates/domains/security/src/incident_response/playbooks/mod.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/incident_response/playbooks/mod.rs). Start at the pinned review anchor **mod credential_compromise**, line 3; an anchor is not a verified runtime effect.

## Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/incident_response/playbooks/mod.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

## Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Expose delegated versioned types; do not create a second serialization authority.

## Testing

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1312 · rust/crates/domains/security/src/incident_response/playbooks/mod.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/incident_response/playbooks/mod.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/incident_response/playbooks/mod.rs.md)

Source Git blob: 238c03116c44f79e4fa00744e9ddb8b50d084a6c. Companion SHA-256: e835e286f45a63a3a0580f72e31d0bed4f50e7c58e7ea2d48ac5960c46bd5fe3.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: module or composition root. Static source verified; runtime NotRun.

#### Review anchors

- [mod credential_compromise, L3](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/incident_response/playbooks/mod.rs#L3)
- [mod device_compromise, L4](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/incident_response/playbooks/mod.rs#L4)
- [mod key_compromise, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/incident_response/playbooks/mod.rs#L5)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
