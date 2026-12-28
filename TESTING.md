# Testing
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

Try it (needs Rust 1.82+):

    cargo run -p unstuck-cli -- plan "Organize my closet" lots
    cargo run -p unstuck-cli -- import unstuck-backup.json

Web app: browser-tested in headless Chromium. Not tested: iOS Safari, running the Windows app.
