# activation.rs design contract

**Contract:** TRUST6-080 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/policies/lifecycle/activation.rs). Pinned source sampled (be30d46642549db57cc1fc9a00f3c9393478cc33). The source defines a scoped policy revision path using record and revision-guard imports.

## Owned behavior

Archive prior policy and activate successor in one scoped publication barrier with expected revision, verified requirements and exact receipt. Preserve existing historic policy.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PolicyActivationRevisionConflict refuses stale publish and keeps previous policy current. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-080-A1

Two updates compete at same current revision: one successor, original correctly archived and no half-switch. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
