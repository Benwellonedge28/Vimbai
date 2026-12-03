# rust/crates/adapters/database/src/shared.rs

Status: D2 candidate; unclaimed local design draft. Target D4.

Source: `0801fdb6807c99f985a6a8ace878cf9de42345c6` / `3023366ff91ec887d2e3b67914599c8458152404`. Review scope: complete file. Proposed interfaces are not existing APIs.

## Authority and integration
SharedRecords owns Book-keyed CRUD, not membership decisions. Existing create/get/list/where_eq/everywhere/update/delete accept raw Book IDs; clean rejects user_id, create overwrites book_id and accepts supplied id, update strips scope fields. Existing tests use MemoryGraph only. Preserve shared ownership distinct from personal Records and platform identity records.

## Proposed contract
Use opaque AuthorizedBookOperation issued by tenancy/authorization, binding deployment, Book, principal, action, record kind and membership revision. Graph transaction boundary validates revision before mutation. Do not introduce a second membership registry. create validates schema and immutable fields, assigns collision-resistant ID or validates authorized imported ID, stamps trusted time, inserts under unique scoped key. update uses expected revision and rejects identity/scope changes rather than silently dropping them. get/list/where_eq enforce scoped predicates and allowlisted property names. everywhere is restricted to purpose-specific membership discovery with verified subject and paginated results; never expose generic cross-Book search to clients. Stable cursor binds scope, query and snapshot revision. Budget exhaustion returns explicit incomplete result, never an authorization success.

## Transaction and recovery
Membership check and write must serialize against revocation using the canonical store transaction or revision fence. If adapter cannot guarantee this, refuse protected mutations. Audit outbox and receipt commit with mutation; retry only with matching operation ID and digest. Offline local membership is authoritative only for local scope; remote revocation freshness is policy-bound. No global lock across independent Books required. Safe Rust; redact fields and avoid logging payloads. Migration inventories callers and replaces raw access incrementally, keeping legacy wrappers internal until verified.

## Acceptance
S1 wrong Book cannot read row. S2 revoked membership cannot commit subsequent mutation. S3 concurrent revocation and write have a valid serial order. S4 immutable id cannot be patched. S5 duplicate scoped ID conflicts. S6 cross-Book enumeration requires explicit authority. S7 pagination never silently truncates authorization evidence. S8 audit failure rolls back mutation. S9 offline grant cannot imply remote permission. S10 legacy MemoryGraph tests retained where secure, plus real adapter tests. Freeze requires Graph and tenancy consumer review.