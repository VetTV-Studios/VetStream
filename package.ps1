[CmdletBinding()]
param(
    [string] $Version = '0.1.0',
    [string] $ObsRundir = 'C:\Users\Vet\vetstream-obs\build_vetstream\rundir\RelWithDebInfo',
    [string] $LauncherExe = 'C:\Users\Vet\vetstream\launcher\src-tauri\target\release\vetstream.exe',
    [string] $OutDir = "$PSScriptRoot\dist"
)

$ErrorActionPreference = 'Stop'
$name = "VetStream-$Version-win64"
$stage = Join-Path $OutDir $name
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force "$stage\engine", "$stage\licenses", "$stage\source" | Out-Null

# Launcher (branded face of the product)
Copy-Item $LauncherExe "$stage\vetstream.exe"

# Stripped OBS engine, no debug symbols, no test config/logs
robocopy $ObsRundir "$stage\engine" /E /XF *.pdb /XD config | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy engine failed ($LASTEXITCODE)" }

# Licenses and corresponding-source offer (GPL)
Copy-Item 'C:\Users\Vet\vetstream-obs\COPYING' "$stage\licenses\OBS-Studio-GPL-2.0.txt"
Copy-Item "$PSScriptRoot\CMakeUserPresets.vetstream.json" "$stage\source\"
Copy-Item "$PSScriptRoot\build-vetstream.ps1" "$stage\source\"

$engineCommit = git -C 'C:\Users\Vet\vetstream-obs' rev-parse HEAD
@"
Corresponding source for the OBS engine binaries in .\engine:
  Repository: https://github.com/VetTV-Studios/obs-studio
  Base release: OBS Studio 33.0.1 (tag 33.0.1)
  Commit built: $engineCommit
  Build configuration: source\CMakeUserPresets.vetstream.json + source\build-vetstream.ps1
  (VS2022 retarget and module strip list are in that preset; no other
  engine source modifications in v1. If the repository ever becomes
  unavailable, contact VetTV-Studios via GitHub for the source offer
  required by GPL-2.0 section 3.)

VetStream launcher (vetstream.exe) is MIT-licensed software by
VetTV-Studios; its source ships in the vetstream repository.
"@ | Set-Content "$stage\SOURCE.txt" -Encoding UTF8

@"
VetStream $Version (alpha) - guided streaming on a stripped OBS engine

UNSIGNED BUILD NOTICE
This is a locally built unsigned package. Code signing is not
configured yet, so Windows SmartScreen may warn when you run it.
Only use VetStream downloads from official VetTV-Studios releases
and verify the SHA-256 published with the release.

FIRST RUN
1. Extract this folder anywhere (for example Documents\VetStream).
2. Run vetstream.exe and complete the 5 setup sections.
3. Add a destination, save its stream key, Save settings.
4. "Generate OBS setup", then "Open VetStream (OBS)".
5. In OBS, pick your webcam device in the Game + Webcam scene.
6. Go Live from the launcher (or Start Streaming in OBS).

KNOWN LIMITS (v1 alpha)
- No browser sources (by design - this removes the largest bloat).
- No virtual camera (needs a signed driver).
- Unsigned capture hooks may be blocked by some anti-cheat titles.
- Multistream goes to the first enabled destination in v1.

The engine window is stock OBS 33.0.1 (Qt) with a reduced module
set; the VetStream-custom simple interface arrives in v2.0 on libobs.
OBS Studio is Copyright (C) the OBS Project contributors, GPL-2.0.
VetStream is not affiliated with the OBS Project or Twitch.
"@ | Set-Content "$stage\README-VetStream.txt" -Encoding UTF8

@"
MIT License

Copyright (c) 2026 VetTV-Studios contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"@ | Set-Content "$stage\licenses\VetStream-Launcher-MIT.txt" -Encoding UTF8

$zip = Join-Path $OutDir "$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $stage -DestinationPath $zip
$hash = (Get-FileHash -Algorithm SHA256 $zip).Hash
"$hash  $name.zip" | Set-Content "$zip.sha256.txt" -Encoding ASCII

$sizeMB = [math]::Round((Get-Item $zip).Length / 1MB, 1)
Write-Output "Package: $zip ($sizeMB MB)"
Write-Output "SHA256: $hash"
