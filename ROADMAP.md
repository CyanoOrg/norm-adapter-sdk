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

- [x] collect/v2 adoption — norm-spec landed `collect/v2` on 2026-11-30
      (D020/D021). The SDK parses the `conformanceSuites` handshake field,
      mirrors the `collect/v2` response, and projects one batch response
      through `MultiPromptContext::from_batch`, gated by byte-for-byte
      equivalence with the `collect/v1` merge under both identities (D002).
- [ ] Each adapter adopts `=0.2.0` and pins a `collect/v2`-era norm-spec
      release under its own host gates (dsh-norm-spec WS3, pi-norm-spec
      WS-E). The SDK ships first because both adapters parse the handshake
      through this crate's strict mirror.
[Upstream decision records](https://github.com/CyanoOrg/norm-spec/blob/main/docs/decisions.md)
