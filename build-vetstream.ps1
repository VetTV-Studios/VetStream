[CmdletBinding()]
param(
    [string] $ObsDir = "$PSScriptRoot\..\vetstream-obs",
    [string] $Cmake = "$env:USERPROFILE\tools\cmake-3.30.5-windows-x86_64\bin\cmake.exe",
    [ValidateSet('Debug', 'RelWithDebInfo', 'Release')]
    [string] $Configuration = 'RelWithDebInfo',
    [switch] $ConfigureOnly
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $Cmake)) { throw "CMake not found at $Cmake (portable 3.30.5 expected)" }

$atl = Get-ChildItem 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\*\atlmfc\include\atlbase.h' -ErrorAction SilentlyContinue
if (-not $atl) {
    throw "MSVC ATL headers missing. Install component Microsoft.VisualStudio.Component.VC.ATL into VS2022 BuildTools (admin): vs_installer.exe modify --installPath `"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`" --add Microsoft.VisualStudio.Component.VC.ATL"
}

Copy-Item "$PSScriptRoot\CMakeUserPresets.vetstream.json" "$ObsDir\CMakeUserPresets.json" -Force

# CMake writes warnings to stderr; in Windows PowerShell that would
# terminate under Stop preference, so gate on exit codes instead.
$ErrorActionPreference = 'Continue'
& $Cmake -S $ObsDir --preset vetstream-x64
if ($LASTEXITCODE -ne 0) { throw "CMake configure failed ($LASTEXITCODE)" }
if ($ConfigureOnly) { return }

& $Cmake --build "$ObsDir\build_vetstream" --config $Configuration --parallel
if ($LASTEXITCODE -ne 0) { throw "Build failed ($LASTEXITCODE)" }

$exe = Get-ChildItem "$ObsDir\build_vetstream" -Recurse -Filter obs64.exe | Select-Object -First 1
if ($exe) { Write-Output "Built: $($exe.FullName) ($($exe.Length) bytes)" }
