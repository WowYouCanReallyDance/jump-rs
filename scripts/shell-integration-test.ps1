# 全量集成测试（PowerShell）：加载 `jump-rs init powershell`，验证 jump-rs / jp 包装函数行为。
# 调用方需保证 jump-rs（或 jump-rs.exe）所在目录已在 PATH 中。
$ErrorActionPreference = "Stop"

$exe = (Get-Command -Name jump-rs -CommandType Application | Select-Object -First 1).Source
if (-not $exe) { throw "PATH 中未找到 jump-rs" }

$base = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [System.IO.Path]::GetTempPath() }
$root = Join-Path $base ("jump-rs-it-" + [Guid]::NewGuid().ToString("N"))
$homeDir = Join-Path $root "home"
$startDir = Join-Path $root "start"
$targetDir = Join-Path $root "target"
New-Item -ItemType Directory -Force -Path $homeDir, $startDir, $targetDir | Out-Null
Set-Content -Path (Join-Path $targetDir "marker.txt") -Value "target"
$env:JUMP_HOME = $homeDir

try {
    $initScript = & $exe init powershell | Out-String
    Invoke-Expression $initScript

    Set-Location $startDir

    jump-rs -m pstest $targetDir | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "mark 失败" }
    if (Test-Path -LiteralPath "marker.txt") { throw "mark 不应触发 cd" }

    jump-rs --list | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "--list 失败" }
    if (Test-Path -LiteralPath "marker.txt") { throw "--list 不应触发 cd" }

    jump-rs pstest
    if ($LASTEXITCODE -ne 0) { throw "jump-rs 跳转失败 (exit $LASTEXITCODE)" }
    if (-not (Test-Path -LiteralPath "marker.txt")) { throw "jump-rs 未切换到目标目录" }

    Set-Location $startDir
    jp pstest
    if (-not (Test-Path -LiteralPath "marker.txt")) { throw "jp 未切换到目标目录" }

    Write-Host "shell-integration-test OK: powershell"
} finally {
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
