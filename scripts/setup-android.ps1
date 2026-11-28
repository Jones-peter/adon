<#
.SYNOPSIS
    Bootstraps local Windows toolchains for standalone adon Android APK builds.
#>
$ErrorActionPreference = "Stop"

Write-Host "==> 1/3 Checking Rust Android targets"
rustup target add aarch64-linux-android x86_64-linux-android

if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
    Write-Host "==> 2/3 Installing cargo-ndk"
    cargo install cargo-ndk
} else {
    Write-Host "==> 2/3 cargo-ndk already installed"
}

Write-Host "==> 3/3 Checking JDK & Android SDK/NDK"
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA "Android\Sdk" }
Write-Host "    Android SDK path: $sdk"

if (Test-Path "$sdk\cmdline-tools") {
    $sdkman = Get-ChildItem "$sdk\cmdline-tools" -Filter "sdkmanager.bat" -Recurse | Select-Object -First 1
    if ($sdkman) {
        Write-Host "    Found sdkmanager: $($sdkman.FullName)"
        Write-Host "    Recommended packages:"
        Write-Host "      & `"$($sdkman.FullName)`" `"platforms;android-35`" `"build-tools;35.0.0`" `"ndk;27.2.12479018`""
    }
} else {
    Write-Host "    [!] Android command-line tools / NDK missing in $sdk."
    Write-Host "        Install Android Studio OR Android commandlinetools + JDK 17+, then run: adon doctor"
}

Write-Host "`nDone! Verify readiness anytime with: cargo run -p adon-cli -- doctor"
