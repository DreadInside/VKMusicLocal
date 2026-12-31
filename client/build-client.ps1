# Сборка Android-клиента VKMusicLocal без Gradle: javac + aapt2 + d8 + apksigner.
# Требуется: JDK 17+, Android SDK (platforms/android-35, build-tools), curl/Invoke-WebRequest для BouncyCastle.
param(
    [string]$OutDir = ""
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$app = Join-Path $root "app\src\main"
$build = Join-Path $root "build"
if (-not $OutDir) { $OutDir = Join-Path $root "dist" }
New-Item -ItemType Directory -Force -Path $build, $OutDir, (Join-Path $root "libs") | Out-Null

function Find-Tool([string]$name, [string[]]$extra) {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($p in $extra) { if ($p -and (Test-Path $p)) { return $p } }
    return $null
}

# --- JDK ---
$javac = $null
$javaHomeCandidates = @($env:JAVA_HOME, "C:\Program Files\Java\latest", "C:\Program Files\Java\jdk-17", "C:\Program Files\Eclipse Adoptium\jdk-17")
$tmpJdk = Join-Path $env:LOCALAPPDATA "Temp\opencode\vkm_build\jdk"
if (Test-Path $tmpJdk) {
    Get-ChildItem $tmpJdk -Directory -ErrorAction SilentlyContinue | ForEach-Object { $javaHomeCandidates += $_.FullName }
}
foreach ($jh in $javaHomeCandidates) {
    if ($jh) {
        $c = Join-Path $jh "bin\javac.exe"
        if (Test-Path $c) { $javac = $c; break }
    }
}
if (-not $javac) { throw "javac не найден. Установите JDK 17+ и задайте JAVA_HOME." }
$jdkBin = Split-Path -Parent $javac
$env:JAVA_HOME = Split-Path -Parent $jdkBin
$env:PATH = "$jdkBin;$env:PATH"
$jar = Join-Path $jdkBin "jar.exe"
$keytool = Join-Path $jdkBin "keytool.exe"

# --- Android SDK ---
$sdk = @($env:ANDROID_HOME, $env:ANDROID_SDK_ROOT, (Join-Path $env:LOCALAPPDATA "Android\Sdk")) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $sdk) { throw "Android SDK не найден. Задайте ANDROID_HOME." }
$platforms = Get-ChildItem (Join-Path $sdk "platforms") -Directory | Sort-Object Name
$androidJar = $null
foreach ($pref in @("android-35", "android-36", "android-37", "android-34")) {
    $cand = Join-Path $sdk "platforms\$pref\android.jar"
    if (Test-Path $cand) { $androidJar = $cand; break }
}
if (-not $androidJar) {
    $p = $platforms | Select-Object -Last 1
    if ($p) { $androidJar = Join-Path $p.FullName "android.jar" }
}
if (-not $androidJar -or -not (Test-Path $androidJar)) { throw "android.jar не найден в $sdk\platforms" }
$btDir = (Get-ChildItem (Join-Path $sdk "build-tools") -Directory | Sort-Object Name | Select-Object -Last 1).FullName
$aapt2 = Join-Path $btDir "aapt2.exe"
$d8 = Join-Path $btDir "d8.bat"
$zipalign = Join-Path $btDir "zipalign.exe"
$apksigner = Join-Path $btDir "apksigner.bat"

# --- BouncyCastle ---
$bc = Join-Path $root "libs\bcprov-jdk18on-1.87.jar"
if (-not (Test-Path $bc)) {
    Write-Host "Скачиваю BouncyCastle..."
    Invoke-WebRequest "https://repo1.maven.org/maven2/org/bouncycastle/bcprov-jdk18on/1.87/bcprov-jdk18on-1.87.jar" -OutFile $bc -UseBasicParsing
}

# --- Чистим прошлую сборку ---
foreach ($d in @("gen", "classes", "dex", "res-compiled")) {
    $p = Join-Path $build $d
    if (Test-Path $p) { Remove-Item -Recurse -Force $p }
}
New-Item -ItemType Directory -Force -Path (Join-Path $build "gen"), (Join-Path $build "classes"), (Join-Path $build "dex") | Out-Null

# --- Ресурсы ---
Write-Host "aapt2 compile/link..."
$resZip = Join-Path $build "res.zip"
& $aapt2 compile --dir (Join-Path $app "res") -o $resZip
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile failed" }
$baseApk = Join-Path $build "base.apk"
& $aapt2 link -I $androidJar --manifest (Join-Path $app "AndroidManifest.xml") -R $resZip --java (Join-Path $build "gen") -o $baseApk --min-sdk-version 26 --target-sdk-version 35 --version-code 4 --version-name "0.4.0" --auto-add-overlay
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed" }

# --- Java ---
Write-Host "javac..."
$sources = @()
$sources += Get-ChildItem (Join-Path $app "java") -Recurse -Filter *.java | ForEach-Object { $_.FullName }
$sources += Get-ChildItem (Join-Path $build "gen") -Recurse -Filter *.java | ForEach-Object { $_.FullName }
$cp = "$androidJar;$bc"
& $javac -encoding UTF-8 --release 11 -cp $cp -d (Join-Path $build "classes") @sources
if ($LASTEXITCODE -ne 0) { throw "javac failed" }

# --- DEX ---
Write-Host "d8..."
$classes = Get-ChildItem (Join-Path $build "classes") -Recurse -Filter *.class | ForEach-Object { $_.FullName }
& $d8 --release --lib $androidJar --min-api 26 --output (Join-Path $build "dex") @classes $bc
if ($LASTEXITCODE -ne 0) { throw "d8 failed" }

# --- Упаковка всех classes*.dex в APK ---
$dexFiles = Get-ChildItem (Join-Path $build "dex") -Filter "classes*.dex"
Push-Location $build
foreach ($d in $dexFiles) {
    Copy-Item $d.FullName (Join-Path $build $d.Name) -Force
    & $jar uf $baseApk $d.Name
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "jar uf failed" }
}
Pop-Location
Write-Host "DEX-файлов: $($dexFiles.Count)"

# --- Встроенные сертификаты (assets) через jar: корректные пути с '/' ---
Push-Location $app
& $jar uf $baseApk "assets"
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "jar uf assets failed" }
Pop-Location

# --- zipalign + подпись ---
$aligned = Join-Path $build "aligned.apk"
& $zipalign -f 4 $baseApk $aligned
if ($LASTEXITCODE -ne 0) { throw "zipalign failed" }
$ks = Join-Path $root "vkml-debug.keystore"
if (-not (Test-Path $ks)) {
    & $keytool -genkeypair -keystore $ks -storepass android -keypass android -alias vkml -dname "CN=VKMusicLocal, O=VKMusicLocal, C=RU" -keyalg RSA -keysize 2048 -validity 10000
    if ($LASTEXITCODE -ne 0) { throw "keytool failed" }
}
$outApk = Join-Path $OutDir "VKMusicLocal-client.apk"
& $apksigner sign --ks $ks --ks-pass pass:android --key-pass pass:android --ks-key-alias vkml --out $outApk $aligned
if ($LASTEXITCODE -ne 0) { throw "apksigner failed" }
Write-Host "Готово: $outApk ($([math]::Round((Get-Item $outApk).Length/1MB,2)) МБ)"
