

# Qualified membership and device snapshot

Status D2 for integrated storage reads and cutover. Source is pinned to 0801fdb6807c99f985a6a8ace878cf9de42345c6. The owner confirmed on 2 December that an attached Book requires owning-organisation membership and that detachment is retired. The isolated selector in Batch 388 retains D4.

## Provider-neutral boundary

Place the read port and typed records in the database adapter, below both tenancy and offline-sync. Do not add an offline-sync dependency on tenancy. Application composition obtains a snapshot from the port, invokes the tenancy selector, then applies action policy and verifies the device. The database returns facts and consistency evidence. It cannot grant permission, and neither client headers nor snapshot JSON can construct an authorized action context.

Proposed object-safe port shape: read_membership(query: &MembershipQuery) -> Result<Option<MembershipSnapshot>, MembershipReadError>. The query contains deployment, Book and verified subject identifiers plus optional issued device ID. A missing Book returns None; a missing membership is an explicit variant inside Some snapshot. Internal errors distinguish unavailable provider, malformed row, duplicate row, cross-scope mismatch and incompatible generation. External responses follow existing route concealment rules.

| Fact | Baseline source | Snapshot contract |
|---|---|---|
| Book ownership | SyncBook row and organisation_id property, absent or empty for legacy standalone | One scoped Book, typed Standalone or Attached(org); verify attached org exists in same deployment. |
| Attached membership | OrganizationMembership platform record | Read exactly one scoped membership for owning organisation and subject. No standalone lookup. |
| Standalone membership | SyncMembership shared row filtered by Book and member_user_id | Read exactly zero or one row for the subject. Refuse duplicates, even if equivalent. |
| Device | SyncDevice shared record | Exact scoped issued ID with owner, state and revision. Actor/device mismatch refuses the protected operation before replay. |
| Authority stamps | Existing rows do not consistently supply this tuple | Record Book revision, applicable authority revision, optional membership and device revisions, policy revision and generation from one consistent view. Missing authority is distinct from revision zero. |

Construct Standalone only for a genuinely absent or empty legacy organisation field. Null, wrong type, whitespace-only nonempty IDs and references to missing organisations require classification and repair before serving the affected Book under the new profile. Verify indexed fields against legacy row values during staging. Role vocabularies stay namespace-specific. Pending, revoked and unknown state cannot grant. Organisation access also does not establish key possession or sync write eligibility.

## Read and write consistency

Resolve the Book and selected membership from one read transaction. Read-only provider mode must issue no DDL. Do not combine separate facade calls across independently pooled connections. On PostgreSQL use a consistent read-only snapshot; protected mutations derive and recheck relevant facts inside the writer fence. Use global order organisation authority, Book authority, device and subordinate keys. Resolve current Book ownership again after acquiring the fence. Retry a changed ownership path from a new transaction without combining old and new evidence. On SQLite the protected writer acquires write access before the check. Use backend conformance to prove these semantics.

A relevant membership change, role/policy revision, attachment or revocation advances matching revisions atomically. Reject stale leases and snapshots at the operation boundary. Failed authority reads never authorize against a cached result. Keep cache and cursor versions fenced by restore generation and authority revision. A restored older backup must obtain a new generation before serving writes or continuation.

## Cutover and acceptance

Take a protected consistent inventory of organisation and standalone memberships, and classify each subject/Book change. Resolve unknown/malformed and duplicate rows without deduplicating authority automatically. Present fallback-dependent grants to eligible owners and require explicit approved organisation membership where needed. Keep historical Book memberships for audit and never treat them as access after cutover. Confirm current ownership and remove detachment operations from direct and hosted paths and shipped client affordances. Preserve legitimate standalone access, audit IDs, Book identity and financial history.

Exercise attached without organisation membership, attached with revoked organisation membership plus active legacy Book membership, eligible attached member, standalone member, wrong scope, duplicate membership, concurrently changing ownership and membership, revocation while sync waits, and stale cursor across restore. D4 integration requires final typed provider port, authority mutations under common fence, approved cutover and evidence on both providers.
