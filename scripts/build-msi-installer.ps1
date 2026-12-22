# Single-file community bootstrap, GPL-3.0-or-later. See installer/README.md.
[CmdletBinding()]
param(
    [string]$Payload,
    [string]$Output,
    [switch]$SkipVerification
)
$ErrorActionPreference = 'Stop'
$repo = (Get-Item -LiteralPath (Join-Path $PSScriptRoot '..')).FullName
if (-not $Payload) { $Payload = Join-Path $repo 'dist/vodka-win64.zip' }
if (-not $Output) { $Output = Join-Path $repo 'dist/VODKA-LOW-SPECS-MSI-V5.exe' }
$Payload = (Get-Item -LiteralPath $Payload).FullName
$Output = [IO.Path]::GetFullPath($Output)
$build = Join-Path $repo 'target/msi-installer'
[void][IO.Directory]::CreateDirectory($build)
Add-Type -AssemblyName System.IO.Compression.FileSystem
$manifest = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::OrdinalIgnoreCase)
$archive = [IO.Compression.ZipFile]::OpenRead($Payload)
try {
    foreach ($entry in $archive.Entries) {
        $name = $entry.FullName.Replace('\', '/')
        if ($name.EndsWith('/')) { continue }
        if ($name -match '(^/|:|(^|/)\.\.?(/|$)|[\x00-\x1f])' -or
            $name -match '(?i)(^|/)(launcher-config\.json|data|cache|saves|game|logs|dumps)(/|$)') {
            throw "Forbidden payload path: $name"
        }
        if ($manifest.ContainsKey($name)) { throw "Duplicate payload entry: $name" }
        $stream = $entry.Open()
        $sha = [Security.Cryptography.SHA256]::Create()
        try { $manifest.Add($name, ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-', '').ToLowerInvariant()) }
        finally { $stream.Dispose(); $sha.Dispose() }
    }
} finally { $archive.Dispose() }
foreach ($name in @('vodka.exe', 'vodka-launcher.exe', 'LICENSE', 'vodka-portable.txt', 'profiles/MSI V5 - 30 FPS sin FG.json')) {
    if (-not $manifest.ContainsKey($name)) { throw "Required payload file missing: $name" }
}
if (@($manifest.Keys | Where-Object { $_ -like 'profiles/*.json' }).Count -lt 9) { throw 'Missing original MSI profiles.' }
function Quote-CSharp([string]$value) { return '@"' + $value.Replace('"', '""') + '"' }
$lines = [Collections.Generic.List[string]]::new()
$lines.Add('using System; using System.Collections.Generic; static class Manifest {')
$lines.Add('internal const string PayloadSha256 = "' + (Get-FileHash -LiteralPath $Payload -Algorithm SHA256).Hash.ToLowerInvariant() + '";')
$lines.Add('internal static readonly Dictionary<string,string> Files = new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase) {')
foreach ($name in @($manifest.Keys | Sort-Object)) { $lines.Add('{' + (Quote-CSharp $name) + ', "' + $manifest[$name] + '"},') }
$lines.Add('}; }')
$manifestFile = Join-Path $build 'Manifest.cs'
[IO.File]::WriteAllLines($manifestFile, $lines, [Text.UTF8Encoding]::new($false))
$compiler = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
if (-not (Test-Path -LiteralPath $compiler)) { throw '.NET Framework 4.x C# compiler is required.' }
[void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($Output))
& $compiler /nologo /codepage:65001 /target:winexe /platform:x64 /optimize+ /debug- /r:System.IO.Compression.dll /r:System.Web.Extensions.dll /r:System.Windows.Forms.dll "/resource:$Payload,payload.zip" "/out:$Output" (Join-Path $repo 'installer/Starter.cs') (Join-Path $repo 'installer/InstallerTests.cs') $manifestFile
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed.' }
if (-not $SkipVerification) {
    foreach ($argument in @('--selftest', '--verificar')) {
        $run = Start-Process -FilePath $Output -ArgumentList $argument -Wait -PassThru -WindowStyle Hidden
        if ($run.ExitCode -ne 0) { throw "Installer $argument failed with $($run.ExitCode)." }
    }
}
Get-FileHash -LiteralPath $Output -Algorithm SHA256
