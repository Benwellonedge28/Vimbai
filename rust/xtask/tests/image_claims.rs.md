# Image inventory test fixtures

Pinned source: [rust/xtask/tests/image_claims.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/image_claims.rs). Git blob `154979e7ebf1c6f7cf75d1d61656db33fee9c021`.

**Observed at the pin.** Tests match pulled and published owned images both directions and ignore an unrelated external image.

**Implementation and preservation contract.** Do not equate test with live registry availability, signature or deployment attestation.

**Acceptance and floor.** Test missing owned publication, unused published image and external unrelated image separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
