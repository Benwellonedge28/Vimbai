# Shared signing configuration fixtures

Pinned source: [rust/crates/common/tests/secret.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/tests/secret.rs). Git blob `fe46cd7d5f4b073683826a7a809c7a98eaf5602a`.

**Observed at the pin.** Tests ensure engine and sync resolve the same secret for known fixtures and deployment-supplied setting takes intended precedence.

**Implementation and preservation contract.** Keep tests isolated and use only disposable synthetic values. No live keys, disclosure, signature-bypass instructions, or authentication readiness inference.

**Acceptance and floor.** Same isolated configuration matches both consumers and explicit synthetic override wins; tests do not access production secrets.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
