# Builds the interface, the desktop app and the Windows installer, then writes the installer's SHA-256 beside it.
#
#   powershell -ExecutionPolicy Bypass -File app\BUILD-INSTALLER.ps1          an unsigned installer
#   powershell -ExecutionPolicy Bypass -File app\BUILD-INSTALLER.ps1 -Sign    a signed and timestamped installer
#   powershell -ExecutionPolicy Bypass -File app\BUILD-INSTALLER.ps1 -Sign -Updates
#                                                   the same, also signed for the Help tab's Check for Updates
#
# BUILD PRISM SURVEY INSTALLER.bat in the project folder runs the first form, and BUILD SIGNED PRISM SURVEY RELEASE.bat
# the last.
#
# Needs Rust, Node.js and, on the first run, a network connection: npm packages, Rust crates and Tauri's installer
# tools (NSIS) are downloaded once. Like the sibling Prism tools, the build runs on CPUs 16 to 31, the efficiency cores,
# because the performance cores of the author's computer are unstable under long builds.
# The result is app\src-tauri\target\release\bundle\nsis\Prism Survey_<version>_x64-setup.exe with a .sha256.txt beside it,
# and a .source.txt naming the tag and commit it was built from. It builds only from a tagged commit with nothing
# uncommitted, and checks that again after the build, so a file changed while it ran stops the release.
#
# -Sign uses the suite's signing scripts rather than a copy of them, so one set of signing settings signs every program.
# OPENSTAGE_SIGN_TOOLS names the folder that holds them (sign_windows.py and check_signatures.py, as in the PrismQDA and
# OpenStage repositories); their own header says which settings and sign-in they need. Tauri is given sign_windows.py as
# its signCommand through a temporary configuration beside the build, so no signing setting goes into tauri.conf.json or
# the repository. check_signatures.py then checks the setup file and every program inside it before the SHA-256 is
# written, so the hash is the hash of the signed file. The build stops if anything is unsigned or has no timestamp.
#
# -Updates (with -Sign) then signs the finished installer with the update key (docs\UPDATES.md): the key is
# .prismsurvey-update.key in the profile folder (or TAURI_SIGNING_PRIVATE_KEY_PATH), its password comes from
# TAURI_SIGNING_PRIVATE_KEY_PASSWORD or is asked for, and the build stops before building if PUBKEY in
# app\src-tauri\src\updates.rs is not the key's public half, or the tag is not v<version>. It writes latest.json beside
# the installer, and previous.json (the published release's latest.json) when there is one: attach both to the release
# with the installer. Before building, the published latest.json is checked as the program checks an offer: an older
# version, at its own release's address, signed with the update key for exactly that file
# (app\src-tauri\examples\check_previous_feed.rs, decision 88). Anything else stops the build, and so does a feed that
# cannot be read for any reason but its not being there yet.

param([switch]$Sign, [switch]$Updates)

$ErrorActionPreference = 'Stop'
if ([Environment]::ProcessorCount -ge 32) {
    [System.Diagnostics.Process]::GetCurrentProcess().ProcessorAffinity = [IntPtr]4294901760
}

$app = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $app

# Every installer is built from a tagged commit with nothing left uncommitted, so a release tag points at the exact
# commit its build came from (CLAUDE.md). The build stops otherwise. The same check is made again once the program is
# built, before anything is hashed or signed.
function Get-BuildSource {
    Push-Location $root
    try {
        $pending = git status --porcelain
        if ($LASTEXITCODE) { throw 'git is needed to check what the build is made from' }
        if ($pending) { throw "There are changes not committed. Commit everything and tag the commit before building:`n$($pending -join "`n")" }
        $found = git describe --exact-match --tags HEAD 2>$null
        if ($LASTEXITCODE -or -not $found) { throw 'This commit has no tag. Tag it (for example v0.1.0) before building, so the release tag points at this build.' }
        [pscustomobject]@{ Tag = $found; Commit = (git rev-parse HEAD) }
    } finally {
        Pop-Location
    }
}
$built = Get-BuildSource
$tag = $built.Tag
$commit = $built.Commit
Push-Location $root
$tagNotes = (git tag -l --format='%(contents)' $tag) -join "`n"
Pop-Location
"Building from tag $tag (commit $commit)"

# The update key is checked before anything is built, so a long build never ends in a refusal.
$updateKey = $null
if ($Updates) {
    if (-not $Sign) { throw '-Updates goes with -Sign: an update is a signed installer' }
    $updateKey = if ($env:TAURI_SIGNING_PRIVATE_KEY_PATH) { $env:TAURI_SIGNING_PRIVATE_KEY_PATH } else { Join-Path $env:USERPROFILE '.prismsurvey-update.key' }
    if (-not (Test-Path $updateKey)) { throw "There is no update key at $updateKey (MAKE PRISM SURVEY UPDATE KEY.bat makes it)." }
    if (-not (Test-Path "$updateKey.pub")) { throw "The public half of the update key is not beside it ($updateKey.pub)." }
    $source = [System.IO.File]::ReadAllText((Join-Path $app 'src-tauri\src\updates.rs'))
    $m = [regex]::Match($source, 'pub const PUBKEY: &str = "([^"]*)";')
    if (-not $m.Success -or -not $m.Groups[1].Value) { throw 'PUBKEY in app\src-tauri\src\updates.rs is empty, so the program would never check for updates (MAKE PRISM SURVEY UPDATE KEY.bat puts it there).' }
    if ($m.Groups[1].Value -ne (Get-Content "$updateKey.pub" -Raw).Trim()) { throw 'PUBKEY in updates.rs is not the public half of the update key; a program built like that would refuse every update.' }
    if (-not $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
        $secure = Read-Host -AsSecureString 'Password for the update key (Enter if it has none)'
        $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringAuto([Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure))
    }
    # The program accepts an update only from its own release, v<version> (src\signed.rs).
    $version = (Get-Content (Join-Path $app 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json).version
    if ($tag -ne "v$version") { throw "The tag is $tag, but the version is ${version}: the program accepts an update only from the release v$version." }

    # The outgoing release's feed, checked before it becomes previous.json (decision 88): first its version, address and
    # signed file name, then its setup file against the update key.
    $ProgressPreference = 'SilentlyContinue'  # Windows PowerShell's progress bar slows a download many times over
    $feedDir = Join-Path $app 'src-tauri\target\previous-feed'
    if (Test-Path $feedDir) { Remove-Item -Recurse -Force $feedDir }
    New-Item -ItemType Directory -Force $feedDir | Out-Null
    $publishedFeed = Join-Path $feedDir 'latest.json'
    $hasPrevious = $false
    try {
        Invoke-WebRequest 'https://github.com/jasonswrench-beep/prism_survey/releases/latest/download/latest.json' -OutFile $publishedFeed -UseBasicParsing -TimeoutSec 30
        $hasPrevious = $true
    } catch {
        $status = $null
        if ($_.Exception.Response) { $status = [int]$_.Exception.Response.StatusCode }
        if ($status -ne 404) { throw "The published latest.json could not be read, so previous.json cannot be checked ($($_.Exception.Message))." }
        'No published latest.json yet, so no previous.json (normal for the first release with updates).'
    }
    if ($hasPrevious) {
        Push-Location (Join-Path $app 'src-tauri')
        try {
            $previousUrl = cargo run --quiet --example check_previous_feed -- $publishedFeed $version | Select-Object -Last 1
            if ($LASTEXITCODE -or -not $previousUrl) { throw 'The published latest.json cannot become previous.json (the reason is above).' }
            $previousSetup = Join-Path $feedDir 'previous-setup.exe'
            Invoke-WebRequest $previousUrl -OutFile $previousSetup -UseBasicParsing -TimeoutSec 600
            cargo run --quiet --example check_previous_feed -- $publishedFeed $version $previousSetup | Out-Null
            if ($LASTEXITCODE) { throw 'The published latest.json cannot become previous.json (the reason is above).' }
        } finally {
            Pop-Location
        }
        "The published latest.json (version $((Get-Content $publishedFeed -Raw | ConvertFrom-Json).version)) is checked; it becomes previous.json."
    }
}

# Leaves the builder's folders out of the program. Rust writes the place of every error message into the program as a
# full path, so a build would carry the Windows account's folder name and this project's folder. The two prefixes are
# replaced by short stand-ins. (The flags go in CARGO_ENCODED_RUSTFLAGS, separated by the character 31, in case a folder
# has spaces in its name.)
$remap = @("--remap-path-prefix=$env:USERPROFILE=/user", "--remap-path-prefix=$root=/prismsurvey")
$env:CARGO_ENCODED_RUSTFLAGS = (@($env:CARGO_ENCODED_RUSTFLAGS) + $remap | Where-Object { $_ }) -join [string][char]31

$signConfig = $null
$dryRun = ($env:OPENSTAGE_SIGN_DRY_RUN -eq '1')
if ($Sign) {
    $tools = $env:OPENSTAGE_SIGN_TOOLS
    if (-not $tools -or -not (Test-Path (Join-Path $tools 'sign_windows.py'))) {
        throw 'OPENSTAGE_SIGN_TOOLS must name the folder that holds the suite''s sign_windows.py and check_signatures.py'
    }
    $python = (Get-Command python -ErrorAction SilentlyContinue).Source
    if (-not $python) { throw 'python was not found, and signing needs it' }
    if (-not $env:OPENSTAGE_SIGN_PUBLISHER) { throw 'OPENSTAGE_SIGN_PUBLISHER is not set: it names the signer the build must see on every file' }
    if (-not $dryRun) {
        & $python (Join-Path $tools 'sign_windows.py') --ready
        if ($LASTEXITCODE) { throw 'signing cannot start: see what is missing above' }
    }
    $signDir = Join-Path $app 'src-tauri\target\signing'
    New-Item -ItemType Directory -Force $signDir | Out-Null
    $signConfig = Join-Path $signDir 'tauri.sign.conf.json'
    @{ bundle = @{ windows = @{ signCommand = @{ cmd = $python; args = @((Join-Path $tools 'sign_windows.py'), '--description', 'Prism Survey', '%1') } } } } |
        ConvertTo-Json -Depth 8 | Out-File -Encoding ascii $signConfig
}

# The Comm Add On's data ships inside the installer; it must be there and readable.
$directory = Join-Path $root 'addons\comm-directory\directory.json'
if (-not (Test-Path $directory)) { throw 'addons\comm-directory\directory.json is missing (prismsurvey addon-build makes it)' }
$null = Get-Content $directory -Raw -Encoding UTF8 | ConvertFrom-Json

Set-Location (Join-Path $app 'ui')
if (-not (Test-Path 'node_modules')) { npm ci --no-audit --no-fund; if ($LASTEXITCODE) { throw 'npm ci failed' } }
npm run build
if ($LASTEXITCODE) { throw 'the interface did not build' }

Set-Location (Join-Path $app 'src-tauri')
if ($Sign) {
    & '..\ui\node_modules\.bin\tauri.cmd' build --ci --config $signConfig
} else {
    & '..\ui\node_modules\.bin\tauri.cmd' build --ci
}
if ($LASTEXITCODE) { throw 'the app did not build' }

# Nothing may have changed while it built: the program must be the tagged commit, or it is not released.
try {
    $after = Get-BuildSource
} catch {
    throw "The project changed while it was built, so this build is not the tagged commit and is not released. $($_.Exception.Message)"
}
if ($after.Tag -ne $tag -or $after.Commit -ne $commit) {
    throw "The project moved from $tag ($commit) to $($after.Tag) ($($after.Commit)) while it was built, so this build is not released."
}

$installer = Get-ChildItem 'target\release\bundle\nsis' -Filter '*-setup.exe' | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($Sign -and -not $dryRun) {
    & $python (Join-Path $env:OPENSTAGE_SIGN_TOOLS 'check_signatures.py') $installer.FullName
    if ($LASTEXITCODE) { throw 'the setup was built, but it is not signed as it should be (see above)' }
}
$hash = (Get-FileHash $installer.FullName -Algorithm SHA256).Hash.ToLower()
"$hash  $($installer.Name)" | Out-File -Encoding ascii "$($installer.FullName).sha256.txt"
"Built from tag $tag, commit $commit" | Out-File -Encoding ascii "$($installer.FullName).source.txt"

if ($Updates) {
    # The update signature covers the exact bytes people download; the code signature above is already inside them.
    & '..\ui\node_modules\.bin\tauri.cmd' signer sign -f $updateKey $installer.FullName
    if ($LASTEXITCODE -or -not (Test-Path "$($installer.FullName).sig")) { throw 'the update signature was not written' }
    $version = (Get-Content 'tauri.conf.json' -Raw | ConvertFrom-Json).version
    # GitHub turns a space in an attached file's name into a dot.
    $published = $installer.Name -replace ' ', '.'
    $feed = [ordered]@{
        version  = $version
        notes    = $tagNotes.Trim()
        pub_date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
        platforms = @{ 'windows-x86_64' = @{
            signature = (Get-Content "$($installer.FullName).sig" -Raw).Trim()
            url       = "https://github.com/jasonswrench-beep/prism_survey/releases/download/$tag/$published"
        } }
    }
    $dir = Split-Path -Parent $installer.FullName
    [System.IO.File]::WriteAllText((Join-Path $dir 'latest.json'), ($feed | ConvertTo-Json -Depth 6), (New-Object System.Text.UTF8Encoding $false))
    # The outgoing release's feed, checked before the build, becomes previous.json unchanged, which Return to the
    # previous version reads.
    $previous = Join-Path $dir 'previous.json'
    Remove-Item $previous -ErrorAction SilentlyContinue
    if ($hasPrevious) {
        Copy-Item $publishedFeed $previous
        "previous.json points at version $((Get-Content $previous -Raw | ConvertFrom-Json).version)."
    }
    "Wrote latest.json beside the installer: attach it (and previous.json, if written) to the release $tag with the installer."
}
"Built $($installer.FullName) from tag $tag"
"SHA-256 $hash"
