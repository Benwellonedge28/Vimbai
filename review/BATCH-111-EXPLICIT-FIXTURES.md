# Batch 111 explicitly specified readiness cases

50 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, runtime, ownership scope and effect identities, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B111-01-A | [Bind event to owner effect and eligible subscription](../rust/crates/platform/events/src/events.rs.md) | Subscriber unavailable leaves event and immutable failed attempt without undoing source effect. |
| B111-01-B | [Bind event to owner effect and eligible subscription](../rust/crates/platform/events/src/events.rs.md) | Two same-named events across distinct scopes do not resolve one another or share subscription. |
| B111-02-A | [Treat cross-pod fan-out as replaceable transport](../rust/crates/platform/events/src/broker.rs.md) | Broker outage leaves event stored and explicitly degraded fan-out. |
| B111-02-B | [Treat cross-pod fan-out as replaceable transport](../rust/crates/platform/events/src/broker.rs.md) | Reconnect plus observed replay from original cursor restores coverage only when checked; merely consuming stays insufficient. |
| B111-03-A | [Bind bounded dedupe to authorization and scope](../rust/crates/platform/events/src/realtime.rs.md) | Same event ID twice to same eligible current channel within window delivers one invalidation. |
| B111-03-B | [Bind bounded dedupe to authorization and scope](../rust/crates/platform/events/src/realtime.rs.md) | Connection reset plus repeated frame still cannot repeat an already confirmed owner effect. |
| B111-04-A | [Differentiate process-local connection and durable read state](../rust/crates/platform/events/src/sockets.rs.md) | Two pods with two local clients each do not individually establish four authoritative applied states. |
| B111-04-B | [Differentiate process-local connection and durable read state](../rust/crates/platform/events/src/sockets.rs.md) | Closed connection pruned at relevant probe, with no claim previous queued data was applied. |
| B111-05-A | [Keep transport modules separate from business owners](../rust/crates/platform/events/src/lib.rs.md) | Process-local mode works without configured broker and remains tagged no cross-pod evidence. |
| B111-05-B | [Keep transport modules separate from business owners](../rust/crates/platform/events/src/lib.rs.md) | Bus event and claimed consumer effect with no domain confirmation remains unknown for that effect. |
| B111-06-A | [Classify webhook delivery by observed recipient stage](../rust/crates/platform/webhooks/src/webhooks.rs.md) | Mock receiver accepts request but supplies no terminal acknowledgement: Accepted only. |
| B111-06-B | [Classify webhook delivery by observed recipient stage](../rust/crates/platform/webhooks/src/webhooks.rs.md) | Disabled endpoint produces no new attempt despite existing events; historical attempt list stays intact. |
| B111-07-A | [Retain compatibility fan-out while testing exact persisted effects](../rust/apps/api-server/tests/event_bus_http.rs.md) | Fixture proves store succeeds while delivery mock is unavailable and attempts stay independently visible. |
| B111-07-B | [Retain compatibility fan-out while testing exact persisted effects](../rust/apps/api-server/tests/event_bus_http.rs.md) | Synthetic other Book read cannot observe first Book's attempt evidence. |
| B111-08-A | [Test recipient scope and independent status evidence](../rust/apps/api-server/tests/webhooks_http.rs.md) | Mock refusal persists exactly one failed attempt and leaves original event intact. |
| B111-08-B | [Test recipient scope and independent status evidence](../rust/apps/api-server/tests/webhooks_http.rs.md) | Eligible mock acceptance of scoped event records Accepted without inventing a terminal receipt. |
| B111-09-A | [Do not infer realtime delivery from calculation route](../rust/crates/application/src/realtime.rs.md) | Synthetic calculation returns compatible value with zero outbox and journal writes. |
| B111-09-B | [Do not infer realtime delivery from calculation route](../rust/crates/application/src/realtime.rs.md) | Expired or unsupported method on qualified route returns failure without registering background work. |
| B111-10-A | [Separate mathematical HTTP regression from scheduler evidence](../rust/apps/api-server/tests/realtime_calc_http.rs.md) | NPV fixture returns expected result and no scheduled task. |
| B111-10-B | [Separate mathematical HTTP regression from scheduler evidence](../rust/apps/api-server/tests/realtime_calc_http.rs.md) | Synchronous error does not enqueue a background retry implicitly. |
| B111-11-A | [Resume staging under the original pending identity](../rust/crates/adapters/database/src/offline_journal.rs.md) | Identical staging across interrupted reply returns same pending identity. |
| B111-11-B | [Resume staging under the original pending identity](../rust/crates/adapters/database/src/offline_journal.rs.md) | Altered digest for original slot conflicts and leaves pending data unchanged. |
| B111-12-A | [Commit signed confirmation and authority effect together](../rust/crates/adapters/database/src/offline_confirmation.rs.md) | Eligible synthetic write records one journal with one durable confirmation. |
| B111-12-B | [Commit signed confirmation and authority effect together](../rust/crates/adapters/database/src/offline_confirmation.rs.md) | Lost response and exact authorized retry returns original result without a second post. |
| B111-13-A | [Apply only the receipt for original pending operation](../rust/crates/adapters/database/src/replica_receipt.rs.md) | Verified receipt clears the one original pending operation when correct. |
| B111-13-B | [Apply only the receipt for original pending operation](../rust/crates/adapters/database/src/replica_receipt.rs.md) | Valid receipt from a different synthetic operation cannot clear this item. |
| B111-14-A | [Requalify owner after restore or retirement](../rust/crates/adapters/database/src/sync_device.rs.md) | Active enrolled fixture qualifies under current policy. |
| B111-14-B | [Requalify owner after restore or retirement](../rust/crates/adapters/database/src/sync_device.rs.md) | Retired device remains readable as eligible history but cannot obtain new admission. |
| B111-15-A | [Validate effective Book ownership and membership at commit](../rust/crates/adapters/database/src/journal_admission.rs.md) | Current active organization membership supports the applicable attached Book route. |
| B111-15-B | [Validate effective Book ownership and membership at commit](../rust/crates/adapters/database/src/journal_admission.rs.md) | Scope ownership changes between planning and admission; stale evidence produces no journal or reroute. |
| B111-16-A | [Bind current authorization to one scoped command digest](../rust/crates/adapters/database/src/journal_security.rs.md) | Unchanged authorized command applies according to exact scoped evidence. |
| B111-16-B | [Bind current authorization to one scoped command digest](../rust/crates/adapters/database/src/journal_security.rs.md) | Regular draft revision before dispatch refuses outside original approval and no new post. |
| B111-17-A | [Keep transport acknowledgment separate from offline owner receipt](../rust/apps/api-server/src/records.rs.md) | Authorized draft response exposes provisional status only. |
| B111-17-B | [Keep transport acknowledgment separate from offline owner receipt](../rust/apps/api-server/src/records.rs.md) | Unavailable backend leaves outcome unresolved and retry uses original ID. |
| B111-18-A | [Keep generic sync separate from the protected financial chain](../rust/crates/platform/offline-sync/src/lib.rs.md) | Eligible encrypted entry updates transfer only. |
| B111-18-B | [Keep generic sync separate from the protected financial chain](../rust/crates/platform/offline-sync/src/lib.rs.md) | Absent current membership returns scoped denial while history retained. |
| B111-19-A | [Fence stable scheduled occurrence across replacement](../rust/apps/worker/src/lib.rs.md) | Concurrent claimants yield one current generation commits. |
| B111-19-B | [Fence stable scheduled occurrence across replacement](../rust/apps/worker/src/lib.rs.md) | Replacement after downstream post before finish resolves original effect and advances schedule once. |
| B111-20-A | [Verify selected store before qualifying a pass](../rust/apps/worker/src/main.rs.md) | Authorized dedicated fixture with once mode yields one attempted pass. |
| B111-20-B | [Verify selected store before qualifying a pass](../rust/apps/worker/src/main.rs.md) | No supported store produces NotExecuted with no fallback. |
| B111-21-A | [Associate worker fixture with actual deployment provider](../rust/apps/worker/tests/deployment_store.rs.md) | Dedicated Postgres fixture yields one occurrence after two passes. |
| B111-21-B | [Associate worker fixture with actual deployment provider](../rust/apps/worker/tests/deployment_store.rs.md) | Missing configured provider yields NotRun and release gate held. |
| B111-22-A | [Qualify repeat passes on actual persistent fixture](../rust/apps/worker/tests/offline.rs.md) | First pass runs, second finds same receipt with no second effect. |
| B111-22-B | [Qualify repeat passes on actual persistent fixture](../rust/apps/worker/tests/offline.rs.md) | Two Books with equal rule labels retain separate occurrences. |
| B111-23-A | [Do not turn local rule evaluation into durable dispatch](../rust/crates/domains/automation/src/engine.rs.md) | Two independent synthetic Book configurations retain isolated results. |
| B111-23-B | [Do not turn local rule evaluation into durable dispatch](../rust/crates/domains/automation/src/engine.rs.md) | After crash, new engine resolves original durable state without minting successor occurrence. |
| B111-24-A | [Version occurrence input independently of task editing](../rust/crates/domains/automation/src/task.rs.md) | Edit before claim permits only expected new revision. |
| B111-24-B | [Version occurrence input independently of task editing](../rust/crates/domains/automation/src/task.rs.md) | Edit after claim preserves admitted old revision; future run can use new. |
| B111-25-A | [Separate attempt status and independent owner outcome](../rust/crates/domains/automation/src/execution.rs.md) | Interrupted call stays Unknown while owner query inaccessible. |
| B111-25-B | [Separate attempt status and independent owner outcome](../rust/crates/domains/automation/src/execution.rs.md) | Proven noncommit hands off approved retry under same semantic owner operation. |
