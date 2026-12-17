# Repository Safe Rust static gate

Source: [rust/xtask/src/safety.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/safety.rs). Pinned Git blob `09d8f8293528aaac7b7a91696702ec638a007340`.

**Observed source behavior:** crate_roots identifies roots; roots_without_the_attribute checks forbid(unsafe_code); unsafe_that_does_something scans source; python_files checks tracked Python.

**Continuation and compatibility contract:** Retain all current checks. Require an exhaustive explicit build-target and supported-feature matrix for qualification, including test/build/example roots; classify externally generated/dependency code separately. No writes.

**Acceptance and proof limit:** A new first-party example without the rule or compiled unsafe effect blocks. A static attribute check on default roots is not runtime or dependency safety proof.

Design-only; runtime evidence NotRun.
