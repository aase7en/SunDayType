# Verification receipt — Windows adapter research

2026-12-23; based on main `eaf617c93770d67b55b52a298564dad053b6c5bd`. Actual native Windows x86_64 MSVC Rust rustc 1.100.1 (20ddd01716a87c0fcf06ae4752d85a4abc15bcdf), LLVM 23.1.5, existing VS Build Tools x64 environment.

- Compile v0.1 core as Rust rlib: PASS.
- Compile `adapter.rs` as x64 Windows native Rust test binary linked to that rlib: PASS.
- Execute synthetic tests: 23 passed, 0 failed, 0 ignored. Both correction directions, switch only after exact acknowledgement, subsequent key reading, candidate acceptance/expiry, denied fields, unsupported input, stale and failed edit, wrong acknowledgement, selection/focus/revision changes, bounded buffer.
- `cargo test --offline --locked` against unchanged v0.1 core: 14 passed, 0 failed.
- Exit code 0; initial source SHA-256 `f08c2cde0f8f0137c022fd866dd0a43b86d07caa4252213e5d669ada0cb64cfe`; native test executable SHA-256 `714b6ab23c13947f9438fdf598cec0911a932f7039145a9578183349c24af4a0`. Artifact not published; output hashes can vary across builds.
- No OS input service, COM registration, key event sink, clipboard, input injection, settings changes, test editor, network inference, real input or credential capture executed. Actual IME/secure-field behavior: NOT RUN.
- Public branch contains synthetic source and docs only; tests are an intentionally narrow probe, not a supported Windows product.

- Reproduced using same checked-in check.ps1 command in x64 developer environment: 23/23 + 14/14, exit 0; second executable SHA-256 011dd3802bdae510dc2453b1c646a55dbdb7db13dc2eeb2e2eac2b6105093882.
