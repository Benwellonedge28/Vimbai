# key_derivation_requirements.rs design contract

**Contract:** TRUST7-081 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/cryptographic_policy/key_derivation_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Delegate generation and purpose-separated key derivation to a qualified provider. Bind context and policy in derived-key metadata.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

KeyDerivationUnqualified cannot substitute default key or expose derivation material. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-081-A1

Changing Book or purpose cannot reuse a qualified key handle from the previous candidate. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
