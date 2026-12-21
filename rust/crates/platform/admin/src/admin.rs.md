# admin.rs design contract

**Contract:** TRUST8-125 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/admin/src/admin.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind verified current administrator, target and action before delegating to effect owner; store scoped disposition independently.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AdministrativeScopeMismatch blocks effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-125-A1

Administrator from different org yields no target mutation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Admin category catalogue projection

### Ownership

This file owns Preserve the existing category labels and expose that the static list only describes the supported classification vocabulary.

### Does not own

This file does not own Enabling features, running maintenance, access control, workflows, or granting authority.

### Invariants

The checked categories function builds its response from FEATURE_CATEGORIES; the presence of a category does not prove any feature is available, active, or deployed.

### Integration

~~~text
Static category vocabulary and optional descriptive edition
   ↓
Admin category catalogue projection
   ↓
Local administrative catalogue reader
~~~

### Scalability

Return the bounded static set for the existing interface; expose future expanded vocabulary under an explicit version.

### Determinism

Canonical ordering follows the existing constant; a new edition must not silently reclassify historic records.

### Resource safety

No provider calls, bodies, secrets or live administrative effects are needed to read this list.

### Errors

Future unknown or absent classifications must not be converted to a feature outcome.

### Serialization

Preserve the existing category response fields and exact labels; version any additional metadata separately.

### Testing

**Proposed; NotRun.** Capture the existing static category order and labels, then compare a category with zero observed features and a feature of unknown status; neither is enabled.
