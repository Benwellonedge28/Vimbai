# Gateway versus engine static address mapping

Pinned source: [rust/xtask/src/gateway.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/gateway.rs). Git blob `aee9ea930353262350e465d889a20bf7b4a83be5`.

**Observed at the pin.** entries and engine_method_routes read declared gateway and API routes; shape normalizes parameter segments and mount helpers account for prefixes.

**Implementation and preservation contract.** Preserve method, mount, prefix-stripping and known skip behavior; never infer authorization, availability or response equivalence from shape alone.

**Acceptance and floor.** Same path wrong method fails; colon/parameter variants normalize appropriately; stripped and unstripped routes must be checked differently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
