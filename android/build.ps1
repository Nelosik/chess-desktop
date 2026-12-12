$ErrorActionPreference = "Stop"

$sdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
$bt = Join-Path $sdk "build-tools\36.0.0"
$platform = Join-Path $sdk "platforms\android-34\android.jar"

$root = $PSScriptRoot
$build = Join-Path $root "build"
$gen = Join-Path $build "gen"
$obj = Join-Path $build "obj"
$dex = Join-Path $build "dex"
$flat = Join-Path $build "flat"

if (Test-Path $build) { Remove-Item -Recurse -Force $build }
New-Item -ItemType Directory -Force -Path $gen, $obj, $dex, $flat | Out-Null

& "$bt\aapt2.exe" compile --dir "$root\res" -o "$flat\res.zip"
& "$bt\aapt2.exe" link `
    -I $platform `
    --manifest "$root\AndroidManifest.xml" `
    --java $gen `
    -o "$build\unaligned.apk" `
    "$flat\res.zip"

$javaFiles = @(Get-ChildItem "$root\src","$gen" -Recurse -Filter "*.java" | ForEach-Object { $_.FullName })
& javac --release 17 -cp $platform -d $obj @javaFiles
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$classFiles = @(Get-ChildItem $obj -Recurse -Filter "*.class" | ForEach-Object { $_.FullName })
& "$bt\d8.bat" --min-api 24 --lib $platform --output $dex @classFiles
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open("$build\unaligned.apk", [System.IO.Compression.ZipArchiveMode]::Update)
[System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, "$dex\classes.dex", "classes.dex", [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null
$zip.Dispose()

& "$bt\zipalign.exe" -f -p 4 "$build\unaligned.apk" "$build\aligned.apk"

$keystore = Join-Path $env:LOCALAPPDATA "chess_rs\android_debug.keystore"
if (-not (Test-Path $keystore)) {
    New-Item -ItemType Directory -Force -Path (Split-Path $keystore) | Out-Null
    & keytool -genkeypair -v -keystore $keystore -storepass android -alias chesskey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Nelosik,O=Chess,C=PL" | Out-Null
}

& "$bt\apksigner.bat" sign --ks $keystore --ks-pass pass:android --key-pass pass:android --out "$root\Chess.apk" "$build\aligned.apk"
& "$bt\apksigner.bat" verify "$root\Chess.apk"
Get-Item "$root\Chess.apk" | Select-Object FullName, Length
