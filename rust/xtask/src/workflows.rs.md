# Workflow static checks and known limitations

Source: [rust/xtask/src/workflows.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/workflows.rs). Pinned Git blob `52cd938d86eac4d28ea12bf39b6435cfa476218e`.

**Observed source behavior:** Text-based workflow checks examine jobs block, service references, Dart triggers, Postgres test configuration and swallowed failures.

**Continuation and compatibility contract:** Keep text checks and legacy outcomes; separately require real YAML parsing and candidate-specific job execution evidence for release. Skip is NotRun/Blocked as policy defines.

**Acceptance and proof limit:** Malformed YAML with a jobs marker must not qualify as release-valid. A passing text check cannot assert an authorized or completed rollout.

Design-only; runtime evidence NotRun.
