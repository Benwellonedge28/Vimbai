# Book restoration and publication authority

Design draft at `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. No live restoration or writable activation qualified. This is the operational design, not the separate `specifications/vbackup/RESTORATION.md` wire-facing specification.

## Modes and identities

Opening existing content presents an authorized read-only inspection or snapshot and grants no authority. Restoring a lost Book proposes preserving existing Book identity and requires evidence of the lost authority, exact cut and current authorized control. Importing a historical snapshot preserves historical provenance without overwriting newer history. An authorized independent copy requires a distinct Book identity via the provisioning owner and an explicit portability decision; the copied proofs are provenance, not live posting permission. A selective restore must state target components, dependencies and omissions; never repair an authoritative ledger by silently copying isolated subsets.

## Plan, verify, then activate

1. Recognize/unlock with approved providers; verify exact artifact and chain binding, supported versions, identities, cut, scope and all required component manifests. No writes to an active Book at this stage.
2. Pin an authorized plan and stage privately. Block outward sync, delivery, stock or ledger side effects. Resolve Book identity, current tenancy, generation and newer authoritative data before a publishable plan can exist; absence from the backup does not prove absence from current history.
3. Ask each owner for independent validation. Storage confirms restore cut and completeness against manifest; Accounting and Ledger Core confirm exact records/link/proof meaning; provider verifies protected operation outcomes against authoritative evidence, including unresolved operations. Current Identity/Tenancy/Security supply admission. Report incompatible or incomplete material as staged/refused, not as recovered.
4. Publish only after separate authorization and current fencing prove one writable authority and a valid active cut. If the effect may exist but activation is unproven, retain the attempt and its restrictions, resolve through the owner, and refuse a competing activation. If no effect is proved, a newly authorized plan may be issued. Preserve original evidence and later committed history, never rolling back by overwriting the original Book.

Interrupted staging can be reclaimed after restricted retention requirements have been satisfied, with active data untouched. Do not delete evidence needed to determine an ambiguous publish. Record only scoped evidence references for operators; contents, keys, financial balances and private metadata are not credentials for publication.

NotRun: restore an approved cut into isolated custody and independently verify exact family and operation history. Negative cases: one required file absent; copied membership stale; same Book with newer committed data; provider possible-effect with lost acknowledgement. Expect no unauthorized publication, no competing write authority, no automatic repost and no loss of later authoritative history.
