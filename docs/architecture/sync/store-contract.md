

# Synchronization transaction and indexed snapshot design

D2 provider design. The [wire contract](protocol-v2.md) defines observable behavior. The store owns scoped persistence and consistency, and application and tenancy own authorization.

## Scope and ownership

Use the typed qualified Book key (deployment ID, Book ID). Physically isolated stores may derive deployment from verified adapter identity. Enforce uniqueness for qualified (actor, device, batch ID), entry ID, sequence and record revision key. Store actor and device ownership with each entry. A compatibility facade cannot independently rewrite these fields or Book authority. Provide one storage-level read projection for ownership, matching membership and revisions. Keep selection and grant evaluation outside storage. Introduce this projection below both platform packages because tenancy already depends on offline-sync. Direct reverse dependency would create a cycle.

## Atomic write ordering

Start a transaction before consuming relevant authority state. SQLite acquires write access up front. PostgreSQL serializes on the qualified Book authority row after any required organisation authority row. All mutators use a single order of organisation authority, Book authority, device and subordinate keys. Document and verify that each relevant membership, Book attachment, policy or revocation mutation participates in this fence.

Revalidate scope and action revisions before receipt lookup. For a matching prior batch return the original receipt. A digest mismatch conflicts. On a new batch, lookup entries by scoped IDs. Refuse divergent entry digests. Pass only novel items in submitted order to the conflict planner, advancing the latest planned revision of each key. Check sequence arithmetic. Atomically write entries, revisions, high-water, device upload acknowledgement, audit and receipt. Track upload acknowledgement separately from the locally applied watermark. An ordered replica payload receipt does not post a journal entry.

Return after confirmed commit. Unknown outcomes resolve via a fresh authorized receipt read on a writer which can prove the commit generation. An absent receipt read from a stale replica proves nothing. Retain exact outcomes through the approved replay horizon. Until retention policy is qualified, preserve replay evidence. Verify backups contain compatible entries, sequences and receipts before serving writes.

## Indexed reads

Authorize the operation and read H in one consistent view. Use index (Book key, seq) for the bounded range and no offset or total-count scan. Validate page continuity before projecting results. Concurrent appends above H do not change the snapshot. Restore invalidates old generations. Quarantine historical gaps, duplicates or mismatches. Do not repair by silently renumbering past entries.

## Qualification

Exercise independent connections with deterministic barriers and persistent SQLite fixtures or PostgreSQL isolated schemas. Fault injection after staged writes must leave all state unchanged. Losing acknowledgement after commit must return the exact stored result on retry. Racing devices receive unique contiguous sequences. Membership changes while awaiting the fence cause refusal or a serial order consistent with authority. Malformed historical rows prevent v2 activation. Show indexed read bounds and absence of cross-Book data. Remaining prerequisites are exact provider DDL/migration, real-engine evidence, the final authority ordering contract and cursor/receipt retention decisions.
