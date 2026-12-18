# dominance.rs design contract

**Contract:** TRUST6-060 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/classification/dominance.rs). Pinned source sampled (f5f135a62eaa941830f3f99ced2d652bbde8ef59). The inspected comparison validates ranks and checks compartment coverage together.

## Owned behavior

Resolve ranks from the same approved registry edition and require both rank dominance and all required compartments for the qualified path. Legacy built-in lookup remains separately labelled.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ClassificationUnqualified on unresolved rank or compartment semantics; no permit. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-060-A1

Higher rank but missing one compartment refuses; same rank plus required compartments allows only the dominance predicate, not effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
