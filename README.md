![Mass Robot Agent banner](assets/banner.png)

# Mass Robot Agent

[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.1.0-blue)]()
[![Implementation](https://img.shields.io/badge/implementation-Rust%20std--only-orange)]()
[![Tests](https://img.shields.io/badge/tests-10%2F10-green)]()

![Animated demo](demo.gif)

Cheap mass-produced robot agents for everyone: start on the **used phone or
laptop you already own**, run **offline-first**, and keep every task inside a
**hard token and energy budget** with an honest cost estimate.

## Vision & Mission

Advance AI-agent evolution 50 years forward: agents that repair themselves,
live on the user's own laptop/PC, and become mass-produced robot agents —
faster and cheaper, so people with small incomes share in this progress too.
Full vision: [Amanah](https://github.com/Alkhasyyatulloh/amanah-agent-foundation),
language: [Nadi](https://github.com/Alkhasyyatulloh/nadi-lang).

## Features

| Feature | What it does |
|---|---|
| Used-device profile | ready at RAM ≥ 1GB, owned hardware costs Rp0 |
| Saver budget | max 2,000 tokens/task, optional work dropped first |
| Energy math | watts × seconds, fraction of 1 kWh per task |
| Cost estimate | token + electricity price per task |
| Offline queue | anti-duplicate, syncs in order when online |
| BOM target | published bill-of-materials target falling per generation |
| Nadi example | saver budget in Al's own language (`examples/budget.nadi`) |

## Quick start

![Visual guide](assets/guide.png)

```bash
cargo test --release   # 10 passed, 0 failed
cargo run --release
```

Verified output:

```text
device ready: true hardware cost: Rp0
saver budget: 2000 tokens, allows 2000: true
task energy: 0.0833 Wh
task cost estimate: Rp30.12
offline pending: 1
synced: ["task-1"]
bom target gen0: Rp500000 gen4: Rp120000
mass robot agent ok
```

## Architecture

![Architecture diagram](assets/architecture.png)

## Need vs built today

![Comparison](assets/comparison.png)

| Need | Built today | Honest limit |
|---|---|---|
| Affordable start | used-device profile, Rp0 hardware | robot body not built yet |
| Cheap tasks | saver budget + cost estimate | prices are inputs, verify locally |
| Offline life | offline-first queue | sync transport is caller's job |
| Mass production | falling BOM target | target, not a factory quote |

## Project structure

```text
src/lib.rs           device, budget, energy, cost, queue, BOM
src/main.rs          verified demo run
examples/budget.nadi saver budget in Nadi
docs/guide.md        visual guide text
tools/make_assets.py original visuals generator
```

## Roadmap

- Installer for Windows/Linux on the user's own laptop/PC
- Local language packs (Indonesian and regional languages)
- Published BOM with real supplier prices per generation
- Robot body reference design from recycled parts

## FAQ

**Do I need new hardware?** No. Start on a device you already own.
**Does it need internet?** No. Tasks queue offline and sync later.
**Is Rp30 guaranteed?** No. It is a measured estimate with stated inputs.

## Donate

PayPal: alkhasyatulloh14@gmail.com

## Attribution

Built by Al Kh with the Amanah foundation and Nadi language. Thank you to
alkhasyatulloh14@gmail.com. MIT licensed.
