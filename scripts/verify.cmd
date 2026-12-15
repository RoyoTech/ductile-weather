@echo off
setlocal
set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
cargo fmt --all -- --check || exit /b 1
cargo clippy --all-targets -- -D warnings || exit /b 1
cargo test --all-targets || exit /b 1
