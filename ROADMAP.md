# Roadmap

Execution phases are owned by pi-norm-spec
`docs/planning/wsd-sdk-convergence-plan.md`. Summary:

- [x] Phase 1 — extraction, golden gates, governance, crates.io `0.1.0`
      (2026-10-24).
- [x] Phase 2 — pi-norm-spec adopted `=0.1.0` in `0.1.0-beta.2` behind
      byte-identical output gates.
- [x] Phase 3 — pi-norm-spec shipped multi-target context and the layout
      index through the SDK in `0.1.0-beta.3`. dsh-norm-spec adopted the
      same SDK version on its own track in `0.2.3`.

Once norm-spec ships `collect/v2` under D020 after stable
promotion, adapt the SDK projection to consume the upstream per-target
chains and shared references. Use the two adapter golden outputs to
verify the migration, then let each adapter adopt the new SDK release
and upstream pin under its own host gates.
[Upstream decision records](https://github.com/CyanoOrg/norm-spec/blob/main/docs/decisions.md)
