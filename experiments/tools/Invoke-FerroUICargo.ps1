<#
.SYNOPSIS
Runs cargo for a FerroUI experiment against a FerroUI checkout kept anywhere.

.DESCRIPTION
The FerroUI experiments (todo-ferroui, pizzashop-ferroui) reference FerroUI as
../../../../FerroUI from each crate. This script copies the workspace into
experiments/artifacts/ferroui-build/one/two/<Workspace>, links
experiments/artifacts/ferroui-build/FerroUI to the checkout so that relative
path resolves, runs cargo there, and removes the copy and the link. Build
output goes to experiments/artifacts/ferroui-target, which is reused between
runs and ignored by git. Neither repository is modified, except that a full
workspace run copies Cargo.lock back.

.EXAMPLE
./experiments/tools/Invoke-FerroUICargo.ps1 -Workspace pizzashop-ferroui -Members domain,shared,infrastructure,api -CargoArgs test

.EXAMPLE
./experiments/tools/Invoke-FerroUICargo.ps1 -Workspace todo-ferroui -FerroUI D:\src\FerroUI -CargoArgs run,-p,todo-desktop
#>
param(
    # Folder name under experiments/.
    [Parameter(Mandatory)][string]$Workspace,
    # Arguments passed to cargo, for example test,-q or build,-p,pizzashop-client.
    [Parameter(Mandatory)][string[]]$CargoArgs,
    # Restricts the workspace members (and default members) of the copy.
    [string[]]$Members,
    # The FerroUI checkout. Defaults to $env:FERROUI_ROOT.
    [string]$FerroUI = $env:FERROUI_ROOT,
    # The rustup toolchain. FerroUI needs Rust 1.96 or later.
    [string]$Toolchain = '1.96.0'
)
$ErrorActionPreference = 'Stop'
if (-not $FerroUI -or -not (Test-Path -LiteralPath (Join-Path $FerroUI 'src/FerroUI.View'))) {
    throw 'Pass -FerroUI or set FERROUI_ROOT to a FerroUI checkout.'
}
$experiments = Split-Path -Parent $PSScriptRoot
$source = Join-Path $experiments $Workspace
if (-not (Test-Path -LiteralPath (Join-Path $source 'Cargo.toml'))) { throw "No Cargo workspace at $source" }
$artifacts = Join-Path $experiments 'artifacts'
$staging = Join-Path $artifacts 'ferroui-build'
$project = Join-Path $staging "one/two/$Workspace"
$link = Join-Path $staging 'FerroUI'
if (Test-Path -LiteralPath $link) { throw "A previous run left $link; remove it first." }
New-Item -ItemType Directory -Force -Path $project | Out-Null
if ($IsLinux -or $IsMacOS) {
    New-Item -ItemType SymbolicLink -Path $link -Target $FerroUI | Out-Null
} else {
    New-Item -ItemType Junction -Path $link -Target $FerroUI | Out-Null
}
$code = 1
try {
    Get-ChildItem -LiteralPath $source -Force | Where-Object Name -ne 'target' |
        ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $project -Recurse -Force }
    if ($Members) {
        $root = Join-Path $project 'Cargo.toml'
        $list = ($Members | ForEach-Object { "`"$_`"" }) -join ', '
        $text = [IO.File]::ReadAllText($root) -replace '(?m)^members = \[.*\]', "members = [$list]" `
            -replace '(?m)^default-members = \[.*\]', "default-members = [$list]"
        [IO.File]::WriteAllText($root, $text)
    }
    Push-Location $project
    try {
        & cargo "+$Toolchain" @CargoArgs --target-dir (Join-Path $artifacts 'ferroui-target')
        $code = $LASTEXITCODE
    } finally { Pop-Location }
    $lock = Join-Path $project 'Cargo.lock'
    if (-not $Members -and $code -eq 0 -and (Test-Path -LiteralPath $lock)) {
        Copy-Item -LiteralPath $lock -Destination (Join-Path $source 'Cargo.lock') -Force
    }
} finally {
    # Delete the link itself, never the checkout it points to.
    [IO.Directory]::Delete($link)
    Remove-Item -LiteralPath (Join-Path $staging 'one') -Recurse -Force -ErrorAction SilentlyContinue
}
exit $code
