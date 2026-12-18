# File companion: Cargo.toml

**Exact source:** [rust/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/Cargo.toml)

**Git blob:** `b509c6f4df352a5d178b678eb7affce1419792e9` · 2864 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Declares the Rust workspace and includes platform offline-sync among members.

**Per-file requirement:** Retain workspace ownership and dependency direction; validate new crate selection against workspace metadata and prevent platform or UI from replacing kernel ownership.

**Acceptance (NotRun):** Given standard and opt-in feature graphs, compare actual selected packages and no-unsafe checks; a missing member or unqualified feature stops that lane without changing legacy feature defaults.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.
