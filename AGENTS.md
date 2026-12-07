# ore (on-chain mining program)

Read before changing anything here. The launcher follows the ORE engineering playbook; this file is the repo-local copy of the rules that matter here.

## What this repo is, and is not
Solana program for mining: miners deploy SOL onto a board of squares, rounds reset, winners claim ORE/SOL. Also the admin flows (wrap, buyback, bury, protocol config).
- `program/` is the SBF program (`ore-program`, lib `ore`). `api/` is the published SDK crate `ore-api` (3.9.2). `cli/` is not a workspace member. `docs/DEPLOY.md` is the maintainer's upgrade runbook.
- Program ID `oreV3EG1i9BEgiAJ8b177Z2S2rMarzak4NMv1kULvWv`. Depends on `steel` 4.0.9, `ore-stake-api` 0.3.0, `ore-mint-api` 0.1.3. Depended on by `ore-api` (HTTP, 3.9.2), `ore-liq` (3.8.22), `x100-app` (3.9.2).
- It is NOT the HTTP API (that is `regolith-labs/ore-api`, which shares the crate name), not the web app, not staking, minting or liquidity. The README is stale: trust `api/src/instruction.rs` and `program/src/lib.rs`.

## Neighbors: what to change where
| Need | Repo |
|---|---|
| How data is shown or indexed (stats, events, chat) | `x100-app`, `ore-api` |
| Staking, stORE, minting, liquidity floor | `ore-stake`, `ore-lst`, `ore-mint`, `ore-liq` |
| Program macros and helpers | `steel` |

## Local build and test
- rustc 1.88.0 (`rust-toolchain.toml`).
- `cargo build-sbf --manifest-path program/Cargo.toml` builds `target/deploy/ore.so`.
- `cargo test --locked` runs the unit tests in `api/` and `program/` (needs `pkg-config` and `libssl-dev`). Say what you actually ran. If you add a test, keep it small and behavioral.

## Risk tier
**Highest.** Change this program only for a serious issue (solvency-class). Any change to instructions, account layouts, constants or fees is a contract change: write the spec and send it to the maintainer before any code.
The maintainer reads this code line by line. Keep it human-readable: short functions, plain names, no clever macros, no speculative guards. The smallest diff wins, and a deletion beats an addition. Reviewer runs the full panel (`/deslop`, `/thermo-nuclear-code-quality-review`, `/no-comments`, `/blast-radius`, `/interrogate`).
- A new `ore-api` version is published by the maintainer only. Every consumer listed above pins to it afterwards.
- Fee and deploy constants live in `api/src/consts.rs`. Read them there.

## Process for every change
1. Confirm this is the right repo (rule below). Read this file, then the task brief.
2. State the intent and the smallest change that meets it. Prefer deleting to adding. No guard for a state you have not shown is reachable.
3. Interfaces shared with another repo: spec them first (`/architect`). The spec goes to the maintainer first for anything here.
4. Implement, reusing existing helpers. Run the local commands above and report exactly what you ran.
5. Self-pass on your diff with `/deslop` and `/no-comments`, then open the PR ready for review using `.github/pull_request_template.md`. Title: `type(scope): subject`.
6. Report the PR to whoever launched you, then apply the independent reviewer's findings. Two rounds maximum. PRs opened by the maintainer's coding agents go through an agent review loop run by the launching bot; PRs from human engineers are not part of it.
7. Never merge, deploy, upgrade a program or publish a crate. The maintainer does that.
8. If the change needs a new crate version published, stop and tell the launcher which crate and version. The maintainer publishes, then you update the pin.

## Wrong-repo rule
If the task needs a change that belongs in another repo (see the neighbors above), stop. Change nothing, and report to the launcher: the repo you think is right and why. Do not "just fix it here".

## Report back
When you open the PR, tell the launcher: PR link, tier, two-sentence summary, net lines changed, the commands you ran and their result, and anything unproven. Keep it short: link first, evidence second, no pasted code.

Never write the maintainer's real name in PR titles, descriptions, commits, branch names, code, comments or docs. Write "the maintainer" or "@HardhatChad".
