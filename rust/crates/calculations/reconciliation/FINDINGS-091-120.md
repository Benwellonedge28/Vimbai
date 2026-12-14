# OVL-091–120 individual design reconciliation

Baseline: Revision 98 register; original destination and acceptance retained verbatim. Design review only; no source or consumer verification.

## OVL-091 — Account resolution

- Original rewrite keys: `kernel/ledger-services`, `accounting`, `adapters`.
- Original destination: Ledger Services indexed scoped resolution; Accounting chart policy.
- Original acceptance: No arbitrary chart truncation; consistent posting eligibility.

- Calculations disposition: Exclude account resolution and eligibility.

- Acceptance gate: No account lookup or posting eligibility in numerical API; supplied amounts remain scoped by caller.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-092 — Control reconciliation

- Original rewrite keys: `kernel/ledger-services`, `accounting`, `payables`, `receivables`, `payroll`, `taxation`, `inventory`.
- Original destination: Ledger Services generic reconciliation; domains supply subsidiary facts.
- Original acceptance: Extensible control types and authoritative snapshot comparison.

- Calculations disposition: Exclude authoritative control reconciliation.

- Acceptance gate: 100 minus 90 = 10; zero difference never certifies independent snapshot agreement.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-093 — Balance replay

- Original rewrite keys: `common`, `receivables`, `payables`, `kernel/ledger-services`.
- Original destination: Shared typed replay; domain movement semantics.
- Original acceptance: Efficient deterministic accumulation; reject malformed movements.

- Calculations disposition: Delegate accumulation; exclude movement replay.

- Acceptance gate: Opening 100 plus 20 minus 30 = 90; malformed movement rejected by owner, not silently zeroed.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-094 — Authorisation semantics

- Original rewrite keys: `platform/access-control`, `platform/identity`, `platform/tenancy`, `security`, `application`.
- Original destination: Application combines Identity, Tenancy, RBAC, ABAC and Zero Trust into one enforcement outcome.
- Original acceptance: Deny and unmet mandatory obligations block protected operations; authoritative attributes only.

- Calculations disposition: Exclude authorisation.

- Acceptance gate: No permission or clearance inputs interpreted as mathematical approval; caller enforces denial.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-095 — Tenancy role authority

- Original rewrite keys: `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `platform/books`.
- Original destination: Tenancy membership; RBAC roles; Books lifecycle; Offline Sync consumes.
- Original acceptance: Access works independently of synchronisation.

- Calculations disposition: Exclude tenancy roles.

- Acceptance gate: Identical numeric inputs across tenants produce identical outputs; no membership lookup.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-096 — Event and webhook subscriptions

- Original rewrite keys: `platform/events`, `platform/webhooks`, `platform/integrations`.
- Original destination: Events internal publication; Webhooks external HTTP delivery.
- Original acceptance: One external delivery lifecycle; preserve shared signing.

- Calculations disposition: Exclude event delivery.

- Acceptance gate: Repeated invocation produces no webhook or event side effects.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-097 — Durable events

- Original rewrite keys: `platform/events`, `adapters`, `runtime`, `application`.
- Original destination: Events durable publication; database transactional outbox; Runtime retries.
- Original acceptance: Commit and event atomicity; recover delivery after outage; durable acknowledgements.

- Calculations disposition: Exclude durable publication.

- Acceptance gate: Numerical success is not commit or acknowledgement; no outbox dependency.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-098 — Socket scalability

- Original rewrite keys: `platform/events`, `runtime`, `platform/tenancy`.
- Original destination: Events delivery; Runtime resource control; Tenancy trusted scope.
- Original acceptance: Backpressure, reconnect cursors, trusted routing and bounded deduplication semantics.

- Calculations disposition: Exclude socket management.

- Acceptance gate: Chunked numerical inputs preserve declared reduction semantics; no transport cursor.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-099 — Alert rules

- Original rewrite keys: `platform/alerts`, `automation`, `workflow`, `runtime`.
- Original destination: Automation generic conditions; Alerts lifecycle and escalation.
- Original acceptance: Explicit authorised overrides; no competing rule evaluator.

- Calculations disposition: Exclude alert rules.

- Acceptance gate: Return variance 10 for actual 110 baseline 100; no threshold or escalation decision.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-100 — Notification semantics

- Original rewrite keys: `platform/notifications`, `platform/events`, `platform/alerts`, `workflow`, `risk`, `budgeting`.
- Original destination: Notifications communication; Workflow lifecycle; Risk and Budgeting determine conditions.
- Original acceptance: Correct event classification; domain thresholds not transport policy.

- Calculations disposition: Exclude notification semantics.

- Acceptance gate: Return signed difference; no message delivery or favourable label.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-101 — Cache consistency

- Original rewrite keys: `platform/cache`, `accounting`, `security`, `runtime`.
- Original destination: Cache disposable optimisation; authoritative snapshot and authorisation context.
- Original acceptance: Version-aware invalidation and resource budgets; never authoritative balances.

- Calculations disposition: Exclude shared cache.

- Acceptance gate: No global mutable cache; changed rate input changes result without stale reuse.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-102 — Books migration

- Original rewrite keys: `platform/books`, `platform/offline-sync`, `platform/tenancy`, `platform/identity`, `platform/access-control`.
- Original destination: Books lifecycle; Tenancy membership; Identity device identity; RBAC roles; Offline Sync replication.
- Original acceptance: Preserve IDs, encrypted history and memberships; reconcile Book taxonomy.

- Calculations disposition: Exclude Books migration.

- Acceptance gate: No Book IDs needed for pure formulas; no migration of encrypted records.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-103 — Encrypted financial operations

- Original rewrite keys: `platform/offline-sync`, `kernel/ledger-core`, `security`, `application`.
- Original destination: Offline Sync replication; authorised environment validates decrypted operations with Ledger Core.
- Original acceptance: Sync acceptance not financial commitment; no untrusted server key disclosure.

- Calculations disposition: Exclude encrypted operations.

- Acceptance gate: No decryption or ledger commitment; only authorised caller supplies operands.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-104 — Placeholder OCR

- Original rewrite keys: `platform/documents`, `multimodal`, `data`, `security`, `adapters`.
- Original destination: Documents lifecycle; Multimodal recognition; Data validation; storage adapter content.
- Original acceptance: Actual recognition evidence and content validation; no fabricated text or confidence.

- Calculations disposition: Exclude OCR.

- Acceptance gate: Missing or ambiguous recognised amount is not zero; validated decimal required.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-105 — GraphQL facade

- Original rewrite keys: `platform/integrations`, `application`, `accounting`, `common/market_data`.
- Original destination: Integrations interface; Application commands; domains and database authoritative results.
- Original acceptance: Real queries and persistence; unknown rates refused; no false success.

- Calculations disposition: Reject fabricated results.

- Acceptance gate: EUR100 with supplied USD/EUR 1.1 gives USD110; absent rate errors, never 1.0 fallback.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-106 — Feature availability

- Original rewrite keys: `platform/admin`, `platform/capabilities`, `platform/monetization`, `platform/books`, `platform/access-control`.
- Original destination: Capabilities discovery; Admin rollout; Monetization entitlement; Books applicability; Access Control authorisation.
- Original acceptance: Separate availability, entitlement, permission and actual health.

- Calculations disposition: Exclude feature administration.

- Acceptance gate: Numerical result does not imply entitlement or service availability.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-107 — Reference Data semantics

- Original rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Original destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Original acceptance: Preserve appropriate design separation; no competing semantic registry.

- Calculations disposition: Consume canonical reference types.

- Acceptance gate: Reject incompatible units; preserve supplied definition version, no independent registry.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-108 — Runtime extraction and composition roots

- Original rewrite keys: `runtime`, `apps/local-runtime`, `apps/api-server`, `apps/sync-server`, `apps/worker`.
- Original destination: Extract reusable execution infrastructure into runtime; keep executable-specific composition and transport in apps. Preserve shared handlers and avoid Runtime depending on API executable. Inject store, security, clock and service interfaces.
- Original acceptance: Workspace registers shared runtime only during implementation; dependency graph acyclic; local, sync and cluster preserve common financial semantics and supported profiles.

- Calculations disposition: Exclude execution infrastructure.

- Acceptance gate: Same complete operands yield same output in local and server execution; no runtime dependency.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-109 — Admission deadline and cancellation semantics

- Original rewrite keys: `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `kernel/ledger-services`.
- Original destination: Runtime owns admission and absolute deadline budget; API maps outcomes to HTTP. Use remaining budget after queue wait, distinguish cancellation from commitment outcome, bound queued work and isolate workloads. Do not assume timeout rolls back a financial write.
- Original acceptance: Queue plus execution respects one deadline; cancellation before commit is distinguishable from committed or uncertain outcomes; test saturation and cancellation at commit boundaries.

- Calculations disposition: Explicit computational budget.

- Acceptance gate: Exhausted budget yields typed error, never partial result presented as complete; caller handles deadline.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-110 — Request versus financial idempotency

- Original rewrite keys: `runtime`, `apps/api-server`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `application`, `adapters/database`.
- Original destination: API owns protocol replay; Application owns operation identity and recovery orchestration; database enforces atomic uniqueness and durable commitment receipt; Ledger Core validates financial invariants. Replace route-specific recovery with typed operation contracts; include all semantically relevant request inputs. Mandatory financial idempotency independent of optional HTTP header.
- Original acceptance: Retries through different transports do not duplicate financial commitments; crash after commit before response recovers receipt; changed semantic input conflicts; verify all financial writer paths and claim atomicity.

- Calculations disposition: Determinism not financial idempotency.

- Acceptance gate: Repeated pure calculation returns same result with no writes; no operation receipt store.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-111 — Worker scheduling and distributed run ownership

- Original rewrite keys: `runtime`, `apps/worker`, `automation`, `workflow`, `application/automation-hands`, `adapters/database`.
- Original destination: Automation owns rule intent and run history; Runtime owns scheduling, execution leases, fencing, retry and recovery; Application automation-hands executes authorised actions. Durable run identity alone is not proof of exclusive resumed execution or exactly-once side effects.
- Original acceptance: Concurrent workers and crash recovery cannot duplicate effects; stale owners fenced; committed actions recovered by operation identity; fault-injection tests cover claim, execution and completion.

- Calculations disposition: Exclude distributed ownership.

- Acceptance gate: No lease, fencing or scheduler; repeated pure work has no external effect.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-112 — Calendar recurrence and execution identity

- Original rewrite keys: `runtime`, `apps/worker`, `automation`, `common/calendar`.
- Original destination: Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration.
- Original acceptance: No collisions between distinct supported instants; explicit precision and timezone; month-end, leap-year, DST and missed-run tests; no silent skipped financial obligations.

- Calculations disposition: Delegate recurrence.

- Acceptance gate: Use supplied Calendar schedule; leap day and month-end conventions explicit, no local recurrence engine.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-113 — Deployment configuration and resource governance

- Original rewrite keys: `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `apps/worker`, `adapters/database`, `platform/identity`.
- Original destination: Runtime centralises typed execution configuration and resource budgets; database adapter owns backend selection; Identity owns credential lifecycle; executable composition roots inject validated settings. Preserve existing CLI/env compatibility; avoid global mutable configuration as reusable library contract.
- Original acceptance: Consistent configuration validation, resource-aware profiles, safe startup/shutdown, no accidental store or credential divergence; invalid configuration diagnosed.

- Calculations disposition: Explicit validated configuration.

- Acceptance gate: No environment reads; invalid precision or budget rejected, no arbitrary global defaults.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-114 — Book capability profiles and runtime routing

- Original rewrite keys: `runtime`, `apps/local-runtime`, `apps/sync-server`, `platform/capabilities`, `platform/books`, `platform/admin`, `adapters/gateway`.
- Original destination: Capabilities and Books own capability definitions and applicability; Admin owns rollout; gateway owns transport routing; Runtime applies deployment resource profile without overriding entitlement or authorisation. Preserve narrow sync surface and existing core/full compatibility.
- Original acceptance: New capability or Book type does not require duplicating routing policy; unavailable operations explicitly refused; no profile bypasses security; compatibility tests across deployments.

- Calculations disposition: Exclude Book routing.

- Acceptance gate: Same operands independent of Book type; caller handles applicability and permissions.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-115 — Application composition and calculation surface

- Original rewrite keys: `application`, `runtime`.
- Original destination: Application owns use-case orchestration, not domain arithmetic, security policy, persistence or runtime execution. Preserve package identity and existing /calc and /calculators contracts until consumer migration is approved.
- Original acceptance: Existing calculator routes remain compatible; cross-domain commands use explicit authoritative contracts without domain-to-domain imports.

- Calculations disposition: Preserve consumer interfaces.

- Acceptance gate: Map existing /calc and /calculators consumers before migration; no HTTP handlers in Calculations.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-116 — Canonical calculation delegation

- Original rewrite keys: `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`.
- Original destination: Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry.
- Original acceptance: All interfaces call canonical calculations; equivalent inputs yield equivalent results; no fabricated or lossy authoritative monetary results.

- Calculations disposition: Canonical delegation mandatory.

- Acceptance gate: PV 110/1.1=100; IRR multiple roots preserved; missing canonical API blocks migration; compare all entry points and precision/error semantics.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-117 — Automation action binding and enforcement

- Original rewrite keys: `application`, `application/automation-hands`, `automation`, `security`, `platform/access-control`, `runtime`, `accounting`, `assets`.
- Original destination: Automation Hands owns action resolution and invocation, Application owns protected business operations, Security and Access Control supply verified decisions, Runtime executes. Replace fixed action catalogue with versioned registration, not arbitrary executable input.
- Original acceptance: Every action has typed input, authenticated execution identity, scoped permission, durable operation identity and structured outcome; unsupported actions fail explicitly. Actual enforcement path remains to verify.

- Calculations disposition: Exclude action execution.

- Acceptance gate: No executable input, registration or protected action invocation; typed numerical operands only.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-118 — Depreciation and period-close ordering

- Original rewrite keys: `application`, `application/automation-hands`, `accounting`, `assets`, `automation`, `workflow`, `runtime`.
- Original destination: Accounting owns close prerequisites and recognition policy; Automation defines rules, Workflow/Application coordinate dependency, Runtime executes. Required depreciation and other adjustments must complete or be explicitly resolved before closure. Continuous reporting never requires closing.
- Original acceptance: Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified.

- Calculations disposition: Delegate depreciation arithmetic.

- Acceptance gate: 100 cost minus 20 residual over 4 equal full periods = 20 per period; no posting or closure; supplied method and dates.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-119 — Standard rule installation identity and concurrency

- Original rewrite keys: `application/automation-hands`, `application`, `automation`, `platform/books`, `adapters/database`.
- Original destination: Books owns applicable default profile; Automation owns rule persistence; Automation Hands supplies versioned templates; database enforces atomic scoped installation identity independent of editable display name.
- Original acceptance: Concurrent initialisation creates one rule per template identity; renaming does not recreate defaults; user changes preserved; template upgrades explicit. Underlying uniqueness not yet verified.

- Calculations disposition: Exclude rule installation.

- Acceptance gate: No template persistence or uniqueness enforcement; no side effects on repeat.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.

## OVL-120 — Period policy and time representation

- Original rewrite keys: `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`.
- Original destination: Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references.
- Original acceptance: Invalid periods rejected; non-calendar fiscal periods and time zones supported; occurrence identity deterministic; no forced monthly closure for every Book type. Preserve existing defaults where applicable and approved.

- Calculations disposition: Consume supplied periods.

- Acceptance gate: Reject invalid dates via Calendar; non-calendar fiscal intervals accepted as supplied; no forced close.

- Outstanding: verify actual interfaces, dependency graph and consumers; execute applicable numerical and boundary tests. Finding remains open.