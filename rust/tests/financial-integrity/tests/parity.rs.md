# Historical calculation fixture parity

Pinned source: [rust/tests/financial-integrity/tests/parity.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/financial-integrity/tests/parity.rs). Git blob `b3d068d11f37316cb39be37cfa91bdc9097b7db3`.

**Observed at the pin.** Reads archived parity fixtures and runs Treasury analytics and absorption costing mappings with explicit fixture/service coverage checks.

**Implementation and preservation contract.** Keep fixture bytes read-only. Historical numeric parity is not proof of current policy correctness or mounted route behavior.

**Acceptance and floor.** A changed output or fixture for an unhandled service fails; no auto-updating expected figures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
