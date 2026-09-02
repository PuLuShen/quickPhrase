#!/usr/bin/env bash
# 本地 CI 脚本（Bash 版本，用于 Linux/macOS）
# 在项目根目录 quick_phrase_tauri/ 下执行：./scripts/ci.sh
#
# 步骤：
#   1. lint       - 运行 cargo fmt --check / clippy / eslint
#   2. test       - 运行 cargo test
#   3. build      - 运行 cargo build --release 与前端构建
#
# 退出码：
#   0 - 所有步骤成功
#   非 0 - 某步骤失败

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TAURI_DIR="${REPO_ROOT}/src-tauri"

SKIP_LINT=0
SKIP_TEST=0
SKIP_BUILD=0
SKIP_FRONTEND=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --skip-lint) SKIP_LINT=1; shift ;;
        --skip-test) SKIP_TEST=1; shift ;;
        --skip-build) SKIP_BUILD=1; shift ;;
        --skip-frontend) SKIP_FRONTEND=1; shift ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

invoke_step() {
    local name="$1"
    shift
    echo "==> $name"
    "$@"
}

# --- Lint ---
if [[ "${SKIP_LINT}" -eq 0 ]]; then
    if command -v cargo >/dev/null 2>&1; then
        invoke_step 'cargo fmt --check' bash -c "cd '${TAURI_DIR}' && cargo fmt --all -- --check"
        invoke_step 'cargo clippy' bash -c "cd '${TAURI_DIR}' && cargo clippy --all-targets -- -D warnings"
    else
        echo 'cargo not found, skipping Rust lint'
    fi

    if command -v npm >/dev/null 2>&1; then
        invoke_step 'npm run lint' bash -c "cd '${REPO_ROOT}' && npm run lint"
    fi
fi

# --- Test ---
if [[ "${SKIP_TEST}" -eq 0 ]]; then
    if command -v cargo >/dev/null 2>&1; then
        invoke_step 'cargo test' bash -c "cd '${TAURI_DIR}' && cargo test --no-fail-fast"
    else
        echo 'cargo not found, skipping Rust tests'
    fi
fi

# --- Build ---
if [[ "${SKIP_BUILD}" -eq 0 ]]; then
    if [[ "${SKIP_FRONTEND}" -eq 0 ]] && command -v npm >/dev/null 2>&1; then
        invoke_step 'npm run build (frontend)' bash -c "cd '${REPO_ROOT}' && npm run build"
    fi
    if command -v cargo >/dev/null 2>&1; then
        invoke_step 'cargo build --release' bash -c "cd '${TAURI_DIR}' && cargo build --release"
    fi
fi

echo 'CI 全部步骤通过'
exit 0
