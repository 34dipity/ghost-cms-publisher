# Local verification

Checked on 2026-10-24 with Rust 1.99.1 and the tools in `mise.toml`.
These results cover scheduling in [issue 27](https://github.com/34dipity/ghost-cms-publisher/issues/27), video card correction in [issue 29](https://github.com/34dipity/ghost-cms-publisher/issues/29), and dependency updates in [issue 33](https://github.com/34dipity/ghost-cms-publisher/issues/33).

## Executable contracts

The workspace tests cover front matter, offline collection preparation, CLI output, HTTP requests, preview cleanup, media changes, and upload retry.
They also check destination-scoped receipts, corrupt state, concurrent state access, explicit remote overrides, and invalid batches before network access.
All 92 workspace tests passed, followed by the workspace documentation tests.
The MCP integration fixture starts the actual stdio binary with dummy credentials and an unused loopback destination.
It negotiates protocol version 2025-06-18, checks all nine tool names and object schemas, and requires the Markdown publishing tool's file argument.
The scheduling fixtures cover metadata corrections before freezing, foreign slug and page collisions, changed remote revisions, interrupted writes, retry adoption, and preservation of completed publication times.
The editor readback regression rejects empty native containers and ignores them beside a complete HTML card.
Native text nested inside links and documents containing only native media or code cards remain accepted.
The route regression preserves root, nested, and Unicode article paths while rejecting network-path URLs and control characters before publication.
Rendering fixtures cover visible image/video/audio captions, escaped labels, paired posters, authored bookmark descriptions and thumbnails, inline-link preservation, ordinary-link fallbacks, and literal Markdown examples.
The Starter size fixture accepts 5,000,000 bytes and rejects 5,000,001 bytes before network access.
The scaffold regression checks quoted multilingual metadata, paths with spaces, overwrite refusal, and path traversal rejection.
The actual `just new` recipe also produced a valid draft with a quoted Japanese title, a comma-containing tag, and a directory containing spaces.

The checked commands are:

```sh
mise x -- just lint
mise x -- just test
mise x -- cargo +1.95.0 check --workspace --all-targets --locked
mise x -- env RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked
mise x -- taplo fmt --check
mise x -- cargo sort --workspace --grouped --check
mise x -- just --fmt --check
dotfiles repository check
```

The Rust 1.95.0 check covers the oldest supported compiler version.
Local runtime tests use macOS on Apple Silicon.
Linux and Windows runtime checks remain the existing CI matrix's responsibility.

## Policy proofs

Kani 0.68.0 with the C Bounded Model Checker (CBMC) 6.11.0 proved the production policy crate as Linux amd64.
The image was `dotfiles-proofs@sha256:8e8c3716a29370da1603df5251d7db4ea1e28479ef96265ae5ee9ce0cc46a42a`.
The runner bounded each invocation to 2 GiB memory, no extra swap, two CPUs, 256 processes, and 900 seconds.
All seven harnesses completed successfully within those limits.

| Harness | Domain | Result |
| --- | --- | --- |
| `publication_decisions_preserve_receipts_and_conflicts` | All remote states, content states, and force values | 57 checks, zero failures, three covers satisfied |
| `accepted_slugs_are_portable_english_identifiers` | Arbitrary byte arrays and lengths 0–64, unwind 66 | 130 checks, zero failures, two covers satisfied |
| `release_start_is_future_aligned_and_after_registered_posts` | Arbitrary unsigned epoch values and the last completed time | 64 checks, zero failures, three covers satisfied |
| `release_slots_are_monotonic_without_overflow` | Arbitrary unsigned start times and slot indexes | 39 checks, zero failures, two covers satisfied |
| `registration_decisions_preserve_completed_and_uncertain_writes` | All local entry and remote observation variants | 69 checks, zero failures, three covers satisfied |
| `video_shapes_preserve_positive_measurements` | All unsigned dimensions and millisecond durations | 64 checks, zero failures, three covers satisfied |
| `metadata_writes_never_unpublish_or_reschedule_posts` | All supported and unknown publication state pairs | 31 checks, zero failures, three covers satisfied |

The policy source SHA-256 is `2997b983fac2372b0439e16654a46a154df2e49805708c39adffb05a1cc9f95a`.
The policy manifest SHA-256 is `82189adef6e96c3e8238684f7e29e02d1f373d3c13d31a8eab7ee49319a0fde4`.
The machine-readable [receipt](proof-receipt.json) binds the results to those inputs and verifier settings.
The fast gate rejects a stale source or manifest, failed verdict, unexpected configuration, or incomplete inventory.
Its regression test plants changed source and false or empty results and confirms rejection.
The filesystem port has a native adapter in the shared crate.
Its failure fixture injects a final preview identity error and requires cleanup of the owned output directory.
Receipt validation checks recorded evidence.
It can't replace running the prover after a policy change.

These proofs establish the decision, measurement, and slug properties within their stated domains.
They assume the adapter accurately observes remote IDs, revisions, and content identities.
They don't prove Markdown/YAML parsers, operating-system persistence and locking, HTTP servers, or Ghost's content conversion.
Known-answer fixtures and the real Ghost rehearsal check those boundaries.
Changes to parser versions, rendering rules, persistence adapters, or supported Ghost behavior require renewed boundary checks.

## Dependencies and credentials

The complete dependency policy check passed with a freshly fetched RustSec database at revision `8a5b8090ef20c9c1b425f3373f28b0b23cc5c7a0`.
The audit configuration used the repository policy with only `advisories.db-path` changed to an isolated database directory.

```sh
mise x -- cargo deny -L error --config /path/to/isolated-deny.toml --offline --locked --workspace check advisories bans licenses sources
```

The refresh uses these versions:

| Dependency | Version |
| --- | --- |
| Reqwest | 0.13.5 |
| jsonwebtoken | 11.1.0 |
| Comrak | 0.57.0 |
| rmcp | 3.7.0 |
| comfy-table | 8.0.1 |
| Nextest | 0.9.149 |

Reqwest explicitly enables query parameters and Rustls with platform trust verification.
JSON Web Token (JWT) authentication still uses HS256 and now shares AWS-LC-RS with TLS.
This removes the unused RustCrypto RSA and elliptic-curve dependency graph, including the crypto-bigint version rejected by the fresh advisory check.
The old RSA advisory exception was removed, leaving no advisory exceptions.
Comrak still omits unused CLI and syntax-highlighting features, and serde-saphyr remains deserialize-only.
The rmcp features retain the stdio server transport.
Cargo's update preview selected zero further packages, and mise reported no available project tool updates.
Cargo upgrade also reported all 36 external dependency candidates current, including incompatible and pinned updates.
The Ghost Alpine image and the pinned Kani and CBMC versions matched their checked upstream releases.
Gitleaks 8.30.1 found no credentials in the workspace's Rust source and tests.

All five GitHub Actions workflows passed actionlint and offline Zizmor checks with pedantic and strict modes enabled.
The release-plz configuration passed validation using the schema generated by release-plz 0.4.0, which the updated action installs.
Release workflows use the pinned Rust toolchain and the native GitHub CLI while retaining protected environments and immutable action references.
GitHub event permissions, environment approval, provenance identity, and release publication were not exercised locally.

## Ghost integration boundary

The owned loopback rehearsal uses Ghost 6.72.0 at the immutable image named in the xtask.
A real multilingual fixture preserved visible text, literal HTML code, a pipe table, and a linked Chinese heading, then skipped an unchanged second publication.
The publisher imports normal content through Ghost's HTML conversion without a complete-body HTML-card wrapper.
The rehearsal reads the stored Lexical document and requires native editor blocks alongside any individual HTML cards.
It also checks returned content, local media URLs, and article fragments before repeating publication.
It removes its container, volumes, temporary credentials, and network on success or failure.
The implementation never reads the production Ghost credential source during a rehearsal.

The archive snapshot used for this check passed the same rehearsal with 125 draft posts and 1,067 uploaded local media URLs.
Readback preserved caption text, bookmark cards, media player kinds, and poster counts alongside text, code, tables, and linked fragments.
Every post skipped during an unchanged second publication.
The scheduling rehearsal verified all 125 scheduled posts, repeated the same registration without changes, and observed a real scheduled-to-published transition.
Scheduling writes changed status and publication time without selecting a newsletter.
The owned container and network were absent after completion.
This checks returned Ghost HTML and HTTP resources rather than a production theme's presentation or a browser's decoder.
The video correction then passed the complete 125-post rehearsal with 1,070 checked local media URLs and twelve populated native video cards.
The fixture deliberately removed video metadata from scheduled and published posts to reproduce the empty editor selector.
Its preview changed no remote document or revision.
The applied repair kept publication states and times, passed complete readback, skipped an unchanged second repair, and rejected a later changed caption.
The native decoder measured the real files and generated frame thumbnails without changing their bytes.
Inspection of the pinned image's `ghost_head` helper confirmed that normal helper output includes the packaged card assets without requiring a native bookmark node.
The dependency refresh repeated the complete 125-post publication and video repair rehearsal successfully with the same media and card counts.
