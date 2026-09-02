# 本地 CI 脚本（PowerShell 版本）
# 在项目根目录 quick_phrase_tauri/ 下执行：./scripts/ci.ps1
#
# 步骤：
#   1. lint       - 运行 cargo fmt --check / clippy / eslint
#   2. test       - 运行 cargo test
#   3. build      - 运行 cargo build --release 与前端构建
#
# 退出码：
#   0 - 所有步骤成功
#   非 0 - 某步骤失败

[CmdletBinding()]
param(
    [switch]$SkipLint,
    [switch]$SkipTest,
    [switch]$SkipBuild,
    [switch]$SkipFrontend
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$tauriDir = Join-Path $repoRoot 'src-tauri'

function Invoke-Step {
    param([string]$Name, [scriptblock]$Action)
    Write-Host "==> $Name" -ForegroundColor Cyan
    & $Action
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name" -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

# --- Lint ---
if (-not $SkipLint) {
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Invoke-Step 'cargo fmt --check' {
            Push-Location $tauriDir
            cargo fmt --all -- --check
            Pop-Location
        }
        Invoke-Step 'cargo clippy' {
            Push-Location $tauriDir
            cargo clippy --all-targets -- -D warnings
            Pop-Location
        }
    } else {
        Write-Host 'cargo not found, skipping Rust lint' -ForegroundColor Yellow
    }

    if (Get-Command npm -ErrorAction SilentlyContinue) {
        Invoke-Step 'npm run lint' {
            Push-Location $repoRoot
            npm run lint
            Pop-Location
        }
    }
}

# --- Test ---
if (-not $SkipTest) {
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Invoke-Step 'cargo test' {
            Push-Location $tauriDir
            cargo test --no-fail-fast
            Pop-Location
        }
    } else {
        Write-Host 'cargo not found, skipping Rust tests' -ForegroundColor Yellow
    }
}

# --- Build ---
if (-not $SkipBuild) {
    if (-not $SkipFrontend -and (Get-Command npm -ErrorAction SilentlyContinue)) {
        Invoke-Step 'npm run build (frontend)' {
            Push-Location $repoRoot
            npm run build
            Pop-Location
        }
    }
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Invoke-Step 'cargo build --release' {
            Push-Location $tauriDir
            cargo build --release
            Pop-Location
        }
    }
}

Write-Host 'CI 全部步骤通过' -ForegroundColor Green
exit 0
