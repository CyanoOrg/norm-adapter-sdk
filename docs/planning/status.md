# Development Status

## Resume here

- `norm-adapter-engine` `0.2.0` is on crates.io and GitHub Releases
  (2026-12-03) from the exact signed tagged candidate `2b594a0`: GitHub
  verifies the `v0.2.0` signature, the tag CI run is green on the same commit,
  the `.crate` carries `2b594a0` in `.cargo_vcs_info.json`, the registry index
  resolves, docs.rs rendered it, and a registry-only consumer (`=0.2.0`,
  isolated `CARGO_HOME`) projected a `collect/v2` batch through `from_batch`
  and parsed the `0.2.0-rc.1` handshake with `conformanceSuites`.
  [SDK 0.2.0 release](https://github.com/CyanoOrg/norm-adapter-sdk/releases/tag/v0.2.0)
- DSH WS3 adopted `=0.2.0` in published `0.3.0-rc.1` with the sealed
  norm-spec `0.2.0-rc.1` payload and the one-call batch projection.
  Pi WS-E is the remaining adoption. Prompt equivalence and host
  request lifecycle each have their own acceptance checks.
  [DSH release](https://github.com/CyanoOrg/dsh-norm-spec/releases/tag/v0.3.0-rc.1)
  · [Pi WS-E](https://github.com/CyanoOrg/pi-norm-spec/blob/main/docs/planning/beta1-readiness-plan.md#ws-e--collectv2-adoption-after-norm-spec-020)
- `0.2.0` is prepared on `release/v0.2.0` (2026-12-02) from `main` `e9f3ee7`:
  workspace version `0.2.0` with the regenerated lockfile, `[Unreleased]`
  promoted to `[0.2.0] - 2026-12-02`, and the four gates green on the exact
  commit. Publication (signed tag `v0.2.0`, GitHub Release, crates.io
  `norm-adapter-engine 0.2.0`) is a maintainer checkpoint; both adapters then
  adopt `=0.2.0` before pinning a `collect/v2`-era norm-spec release.
- D002 is implemented on branch `feat/collect-v2-batch-projection` (2026-12-02):
  `NormCompatibility.conformanceSuites` (`#[serde(default)]`, strict as
  before), the `collect/v2` mirrors, and `MultiPromptContext::from_batch`,
  which projects one batch response into the same `MultiPromptContext` the
  per-target `collect/v1` merge renders. The migration gate is byte-for-byte
  equivalence under both identities; `from_batch` fails closed on the wrong
  protocol and on a reference whose path no earlier scope rendered in full.
  Gates: fmt, strict Clippy, rustdoc, 25 tests. Next: `0.2.0` release
  preparation after the PR merges, then the adapters' WS3/WS-E adoptions.
- `norm-adapter-engine` `0.1.0` is on crates.io and GitHub Releases from
  the exact signed tagged candidate `34ef0f5`.
  [SDK 0.1.0 release](https://github.com/CyanoOrg/norm-adapter-sdk/releases/tag/v0.1.0)
- Phase 2 and Phase 3 are complete. Pi introduced the exact `=0.1.0` pin
  in beta.2 and shipped the multi-target and layout projections in
  beta.3. DSH adopted the same SDK pin in 0.2.3 under D020 and retains
  it in 0.2.5.
  [Pi beta.3](https://github.com/CyanoOrg/pi-norm-spec/releases/tag/v0.1.0-beta.3) ·
  [DSH 0.2.3](https://github.com/CyanoOrg/dsh-norm-spec/releases/tag/v0.2.3) ·
  [DSH 0.2.5](https://github.com/CyanoOrg/dsh-norm-spec/releases/tag/v0.2.5)
- Candidate follow-up after host validation. If multiple adapters need
  structured provenance for request audit or write preparation, consider
  exposing ordered targets and path/digest references alongside the
  existing prompt. D002's current prompt deliberately omits digests.
  Preserve its byte-equivalence gates under both identities. A public
  output change needs a decision and its own compatibility evidence.
  Hosts own target admission, expiration, and write policy under D001.
  [SDK decision records](../decisions.md)

## Extraction and first release

- Phase 1 complete (2026-10-24). The maintainer confirmed the crate name
  `norm-adapter-engine` over the single-name alternative (2026-10-24).
  Phase 1 skeleton had landed 2026-10-23: The repository exists under
  `CyanoOrg/norm-adapter-sdk` (public since 2026-10-24: free-plan private
  repositories cannot carry rulesets, so the maintainer approved flipping
  public and arming governance in one motion),
  and `norm-adapter-engine` `0.1.0` builds green with the four modules
  extracted from dsh-norm-spec `0.2.1`, identity-parameterized per D001:
  `norm_protocol.rs` (copied verbatim — already host-neutral),
  `prompt_context.rs`, `multi_prompt_context.rs`, `layout_index.rs`
  (constructors take `&AdapterIdentity`; error codes carry the adapter's
  product prefix at runtime). Sixteen unit tests preserve the dsh `0.2.1`
  golden output through a test-only DSH identity, and `cargo fmt`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`, and
  `cargo doc --workspace --no-deps` all pass on the initial extraction.
- Phase 1 closure evidence: the family CI gate (`rust-quality`) is green
  on every push; cross-identity golden fixtures lock byte-for-byte parity
  with both adapters' current implementations (19 tests); organization-team
  access and the D014-style
  rulesets are live (2026-10-24): `main-integrity`, `main-quality`,
  `main-review` (review-layer bypass for `norm-release-managers` only), and
  `release-tag-immutable`, all active with no other bypass; maintainer naming review of the
  repository and crate labels before the first crates.io publication.
- Phase execution and adoption evidence live in the
  [WS-D convergence plan](https://github.com/CyanoOrg/pi-norm-spec/blob/main/docs/planning/wsd-sdk-convergence-plan.md)

## Verification

- 2026-10-23 initial extraction: fmt/clippy/test/doc green, 16/16 tests.
