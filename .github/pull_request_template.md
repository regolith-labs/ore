<!-- Save as .github/pull_request_template.md in each core repo. Keep the whole body short. -->
## Why
<One or two sentences: the problem, not the solution.>

## What changed
<Two or three lines. Net lines: +N / -N.>

## Feature
Feature name: <name, or "none" for a single-repo change>
Sibling PRs: <links to the PRs in the other repos, or "none">
Merge order: <e.g. 1. Nick upgrades ore program -> 2. ore-api (this works with the old program) -> 3. x100-app>

## Risk tier
Risk tier: <Highest | High | Normal>

## Tested locally
<Exact commands and results, e.g. cargo test --locked: 42 passed; dx serve --web: stake page checked. For multi-repo: localnet.sh + local API + dx serve end-to-end result.>
Not tested: <anything unproven, or "nothing">

## Review
Reviewer verdict: <SHIP | SHIP WITH CHANGES | DON'T SHIP> (round <1|2> of 2)
Models: coder <model>, reviewer <model>
Unresolved points: <list, or "none">
