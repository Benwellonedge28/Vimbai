# Targeted consumer discovery
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575.
Workspace rust/Cargo.toml read to EOF. Direct dependency evidence:
- rust/crates/application/automation-hands/Cargo.toml (b840b6d29c4011e4d511ba90042ab74a3636f85e): accounting = { package = "vimbai_service_accounting", path = "../../domains/accounting" }. EOF.
- rust/apps/api-server/Cargo.toml (1178b01ccff2fcb6e816f01ba4ac9aa915ae1122): accounting = { package = "vimbai_service_accounting", path = "../../crates/domains/accounting" }. First 3000 characters only.
- rust/tests/financial-integrity/Cargo.toml (bbb77175b97054c1f2e3d387dff47c4752091f97): vimbai_service_accounting = { path = "../../crates/domains/accounting" }. EOF.
- rust/apps/worker/Cargo.toml depends on automation_hands; indirect path established, not proof of execution.
Other complete manifests inspected: application, local-runtime, sync-server, gateway, tests/support, tests/scale. No matching accounting line returned. Not exhaustive.
Broad domain search remains at cursor 42.2.21.5, 34 skipped files. Two oversized bulk requests rejected; groups of five succeeded. No Common or Calculations Rust read.
