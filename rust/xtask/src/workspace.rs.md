# Workspace membership inventory

Source: [rust/xtask/src/workspace.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/workspace.rs). Pinned Git blob `efb98aa1e170850a43832e3bc69856f1d3e181bc`.

**Observed source behavior:** Reads workspace membership, explicit exclusions and discovered crates to find in-scope gaps.

**Continuation and compatibility contract:** Keep parser conventions and documented exclusions. Treat generated, excluded and unattached paths as distinct from qualified builds. No broadening of workspace without approved manifest change.

**Acceptance and proof limit:** A crate present on disk but outside workspace remains a finding; legitimate explicit exclusions remain distinguishable. No implication that skipped targets were compiled.

Design-only; runtime evidence NotRun.
