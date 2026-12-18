# Gateway routing and method fixtures

Pinned source: [rust/xtask/tests/gateway_addresses.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/gateway_addresses.rs). Git blob `641b64e5e22d021e79aea598d5f618d7d400a28d`.

**Observed at the pin.** Tests verify compatible prefix stripping, parameter equivalence, method and address coverage, valid port, no ungrounded route and nonempty scan.

**Implementation and preservation contract.** Do not permit a synthetic route or catch-all to bypass declared owner mapping. No claim of runtime auth.

**Acceptance and floor.** Preserve fixtures for stripped and unstripped entries, wrong method, port mismatch and missing engine route.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
