# GitPulse

[![CI](https://github.com/srktnc/gitpulse/actions/workflows/ci.yml/badge.svg)](https://github.com/srktnc/gitpulse/actions/workflows/ci.yml) · **[Interactive demo](https://srktnc.github.io/gitpulse/)** · [Download](https://github.com/srktnc/gitpulse/releases/latest) · [MIT](LICENSE)

Turn local Git history into an offline dashboard and a shareable activity SVG.

## Package installation

Install [srktnc-gitpulse](https://crates.io/crates/srktnc-gitpulse) with stable Rust.

```sh
cargo install --locked srktnc-gitpulse --version 0.1.0
```

With [Homebrew](https://github.com/srktnc/homebrew-packages#homebrew), review the [formula](https://github.com/srktnc/homebrew-packages/blob/main/Formula/gitpulse.rb) before trusting it.

```sh
brew tap srktnc/packages
brew trust --formula srktnc/packages/gitpulse
brew install srktnc/packages/gitpulse
```

## Analyze a local checkout

Download a release binary, or run with Git and stable Rust

```sh
cargo install --git https://github.com/srktnc/gitpulse --tag v0.1.0 --locked
gitpulse analyze . --out activity
```

Open `activity/index.html` offline. Paste `activity.svg` into a README for a compact 24-hour chart, or load `report.json` in the demo. Use a new output directory on each run to avoid overwriting reports.

## How to read the report

- Each non-merge commit reachable from HEAD counts once. Hours and calendar days use author-local time. Contributors are grouped by author display name with Git mailmap applied.
- File counts are touches. Extension totals are lines added plus deleted. Binary files count toward touches only. Renames count as a deletion and addition. Daily growth is cumulative net lines across the scanned history.
- Shallow clones show partial history. Large histories need memory for Git's numstat output. Only run on trusted repositories. The HTML and JSON contain author names and file paths. Inspect them before sharing. The SVG only includes counts.

Exit 2 indicates invalid arguments, Git failure or output failure.


## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

[Examples](examples/) · [Contributing](CONTRIBUTING.md) · [Changes](CHANGELOG.md)
