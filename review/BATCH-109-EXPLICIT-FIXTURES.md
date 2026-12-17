# Batch 109 explicitly specified readiness cases

46 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, pinned route and backend fixture identity, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B109-01-A | [Derive write outcome from independent owner](../rust/apps/api-server/src/idempotency.rs.md) | Response lost after durable effect: exact original receipt resolved from owner without duplicate. |
| B109-01-B | [Derive write outcome from independent owner](../rust/apps/api-server/src/idempotency.rs.md) | Changed request with same key conflicts; owner effect history is untouched. |
| B109-02-A | [Preserve cursor/array compatibility and explicit coverage](../rust/apps/api-server/src/pagination.rs.md) | Existing unpaged caller retains array behavior; typed client gets separately requested envelope. |
| B109-02-B | [Preserve cursor/array compatibility and explicit coverage](../rust/apps/api-server/src/pagination.rs.md) | Changing Book or expected snapshot between pages rejects qualified merge and yields no false completeness. |
| B109-03-A | [Retain bounded admission and classify expiry by phase](../rust/apps/api-server/src/limits.rs.md) | Synthetic full queue refuses with no business start. |
| B109-03-B | [Retain bounded admission and classify expiry by phase](../rust/apps/api-server/src/limits.rs.md) | Mutation times out after start; client resolves original effect identity and performs no duplicate. |
| B109-04-A | [Apply typed scope at every record boundary](../rust/apps/api-server/src/records.rs.md) | Approved user-only route works without Book where declared; Book-only route requires Book authority. |
| B109-04-B | [Apply typed scope at every record boundary](../rust/apps/api-server/src/records.rs.md) | Authorized access to Book A does not admit unrelated Book B record. |
| B109-05-A | [Distinguish unsupported transport and observed delivery](../rust/apps/api-server/src/outbound.rs.md) | Declared HTTPS with this adapter returns unsupported with no alternative dispatch. |
| B109-05-B | [Distinguish unsupported transport and observed delivery](../rust/apps/api-server/src/outbound.rs.md) | Approved mock adapter accepts but no recipient acknowledgment leaves Accepted, not Delivered. |
| B109-06-A | [Preserve Bank Feed service prefix and noncustodial scope](../rust/apps/api-server/src/service_bank_feed.rs.md) | Bank-feed rules and neighboring service rules each resolve their original owner. |
| B109-06-B | [Preserve Bank Feed service prefix and noncustodial scope](../rust/apps/api-server/src/service_bank_feed.rs.md) | A synced transaction without matched Accounting receipt remains observed only. |
| B109-07-A | [Verify gateway build context exclusions](../gateway/go/.dockerignore.md) | Required config remains in staged context at pinned digest. |
| B109-07-B | [Verify gateway build context exclusions](../gateway/go/.dockerignore.md) | An exclusion removes required config: qualification fails before release. |
| B109-08-A | [Trace module and Go build features to runtime artifact](../gateway/go/go.mod.md) | Go tests run against pinned module/dependencies and record runner/toolchain identity. |
| B109-08-B | [Trace module and Go build features to runtime artifact](../gateway/go/go.mod.md) | Toolchain or lock mismatch blocks artifact provenance even if binary prints same version. |
| B109-09-A | [Record resolved routes and explicit prefix policy](../gateway/go/config/config.go.md) | Explicit false remains distinguishable from omitted in test resolution. |
| B109-09-B | [Record resolved routes and explicit prefix policy](../gateway/go/config/config.go.md) | Unavailable catalog prevents qualified dependent-route readiness without pretending unrelated routes vanished. |
| B109-10-A | [Version the gateway-engine route catalog](../gateway/go/config/services.json.md) | Synthetic route with preserved prefix reaches matching owner fixture only. |
| B109-10-B | [Version the gateway-engine route catalog](../gateway/go/config/services.json.md) | Packaged engine and gateway have differing route manifest digests: hold cutover pending qualified compatibility. |
| B109-11-A | [Separate scoped routing, retry and durable effect](../gateway/go/main.go.md) | Two prefixes sharing target retain separate rewrite policy. |
| B109-11-B | [Separate scoped routing, retry and durable effect](../gateway/go/main.go.md) | Timed-out synthetic write requires original outcome lookup without a second effect. |
| B109-12-A | [Do not promote advisory notifications into owner effects](../gateway/go/events.go.md) | Bus disabled after authorized proxy response: no certified delivery. |
| B109-12-B | [Do not promote advisory notifications into owner effects](../gateway/go/events.go.md) | Advisory feed without owner proof can refresh an eligible read but cannot post a journal. |
| B109-13-A | [Scope helper regressions to exact feature](../gateway/go/main_test.go.md) | Health helper succeeds but candidate route suite not run remains unqualified. |
| B109-13-B | [Scope helper regressions to exact feature](../gateway/go/main_test.go.md) | Synthetic read/write event mappings do not produce payment or external effects. |
| B109-14-A | [Keep upstream admission separate from business result](../gateway/go/middleware/circuit_breaker.go.md) | Synthetic low sample stays below legacy trip threshold under its documented policy. |
| B109-14-B | [Keep upstream admission separate from business result](../gateway/go/middleware/circuit_breaker.go.md) | Once breaker is open a new fixture call is rejected before dispatch; existing unknown operation stays unresolved. |
| B109-15-A | [Distinguish standalone retry helper from wired proxy](../gateway/go/middleware/retry.go.md) | Nonretryable typed result stops next attempt. |
| B109-15-B | [Distinguish standalone retry helper from wired proxy](../gateway/go/middleware/retry.go.md) | Assembled proxy replay test uses observed attempt records, not standalone helper result. |
| B109-16-A | [Local capacity limits are not entitlements](../gateway/go/middleware/ratelimit.go.md) | Synthetic exhausted bucket refuses without downstream dispatch. |
| B109-16-B | [Local capacity limits are not entitlements](../gateway/go/middleware/ratelimit.go.md) | Two instances with passing local counters do not establish global quota. |
| B109-17-A | [Forward verified actor context without inventing grants](../gateway/go/middleware/auth.go.md) | Valid approved synthetic credential produces expected verified actor. |
| B109-17-B | [Forward verified actor context without inventing grants](../gateway/go/middleware/auth.go.md) | Ordinary anonymous public identity request has no downstream verified actor. |
| B109-18-A | [Retain anonymous and scoped actor regression cases](../gateway/go/middleware/auth_test.go.md) | Valid authenticated fixture keeps requested Book selector separate from grant result. |
| B109-18-B | [Retain anonymous and scoped actor regression cases](../gateway/go/middleware/auth_test.go.md) | Ordinary public fixture invokes only declared handler with no verified actor. |
| B109-19-A | [Tie Book context to one verified actor and Book](../gateway/go/middleware/book_context.go.md) | Eligible B1 fixture receives B1 membership context. |
| B109-19-B | [Tie Book context to one verified actor and Book](../gateway/go/middleware/book_context.go.md) | B2 membership store unavailable remains Unavailable and cannot use B1 context. |
| B109-20-A | [Distinguish pass-through from valid scoped membership](../gateway/go/middleware/book_context_test.go.md) | Same actor/Book read uses eligible cached context where policy allows. |
| B109-20-B | [Distinguish pass-through from valid scoped membership](../gateway/go/middleware/book_context_test.go.md) | Second Book under same actor still requires its own membership evidence. |
| B109-21-A | [Preserve access token compatibility without granting membership](../gateway/go/utils/jwt.go.md) | Current authorized synthetic access fixture resolves its expected sub. |
| B109-21-B | [Preserve access token compatibility without granting membership](../gateway/go/utils/jwt.go.md) | Naturally expired access fixture supplies no actor. |
| B109-22-A | [Cover old and new credential purposes explicitly](../gateway/go/utils/jwt_test.go.md) | Valid synthetic older access shape still identifies the expected principal. |
| B109-22-B | [Cover old and new credential purposes explicitly](../gateway/go/utils/jwt_test.go.md) | A normal valid fixture refresh credential works only on its separately scoped exchange contract, not business access. |
| B109-23-A | [Pin dependency checksum provenance for candidate tests](../gateway/go/go.sum.md) | Unchanged module inputs reproduce same reviewed dependency selection. |
| B109-23-B | [Pin dependency checksum provenance for candidate tests](../gateway/go/go.sum.md) | Changed checksums invalidate build evidence until requalified and reviewed. |
