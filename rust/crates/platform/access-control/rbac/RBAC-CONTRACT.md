# RBAC contract: scoped permission facts

**Proposed at Vimbai `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`; tests Not Run.** Named in Access Control Design §9. Implementations must reconcile §§10–20, 57–58, 61 and 63 with the existing `vimbai_rbac` package, rather than creating a new store. Current anchor files: `src/assignment.rs`, `src/permission.rs`, `src/role.rs`, `src/store.rs`. This specifies intended compatibility and qualified behavior, not new signatures.

## Authoritative inputs and mutation order

The caller owns the state and provides a bounded revision snapshot, a trusted evaluation instant, exact subject and tenant/Book/resource scope, and a canonical permission. Tenancy and Books independently attest context; RBAC must not infer membership from an assignment. Query, effect and administrative permissions are distinct. Tenant/Book scoping matches exact IDs or an explicit owner-approved containment relation; scope omission is not an all-Books grant.

For a role/assignment change: require permission to administer the exact scope; validate identifiers, permission registry references, role relationships, scope containment, explicit validity and graph acyclicity against one revision; require authorized replacement against the expected version, never a collision overwrite; pass the candidate to the owning persistence path and publish only its accepted revision. A failed validation or stale revision leaves the prior revision unchanged. Traversal is budgeted; incomplete graph validation cannot publish partial grants. Do not infer mutable global state or clock.

## Resolution and compatibility

Take only roles attached to the exact canonical actor and currently valid scope/time. For finite prospective intervals, require activation inclusive and expiry exclusive; accept explicit open-ended validity only under policy. Do not interpret unknown timestamp as unlimited. The historical zero sentinel may be decoded only for the identified legacy representation and remains traceable to that representation. Traverse approved edges within valid scope, deduplicate role contributions and resolve exact canonical permissions. A wildcard remains a compatibility input until its expansion/containment is verified against the applicable registry revision; an unrecognized permission must not match a qualified request just because a wildcard exists.

Return scoped evidence with evaluated revision/time, matched grant, or bounded reason why the required grant cannot be proven. Authorize explanation visibility independently. The existing compatibility facade continues to serve existing callers; a partial read, legacy decision, or permission-only result is not a Security outcome. Cache evidence only within its revision, scope and decision validity; requalification requires a current snapshot. Do not publish role grants from unconfirmed storage.

## Acceptance (Not Run)

- A Book-A assignment valid through instant 20 matches its registered permission at 19; at 20 or with Book-B substituted no role contribution reaches Security. Check attested revisions and scope, not a count alone.
- Two roles in a reviewed acyclic inheritance graph produce exactly one canonical inherited permission; adding a cycle, unknown parent or out-of-scope edge is rejected before publication, with the original revision unchanged.
- An existing assignment identifier cannot silently replace a different assignment. An explicitly authorized update with matching prior revision can be accepted; replay against stale revision is refused or resolves the original confirmed change through its owner.
- The legacy decoder records the zero-sentinel mapping; a new assignment with missing mandatory validity fails validation. A legacy wildcard must not qualify an unknown new operation at a newer registry revision.
