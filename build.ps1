param(
    [string]$NDK_HOME
)

$ErrorActionPreference = "Stop"

if ($NDK_HOME) {
    Write-Host "Using NDK_HOME from parameter: $NDK_HOME"
    $env:NDK_HOME = $NDK_HOME
}
elseif ($env:NDK_HOME) {
    Write-Host "Using NDK_HOME from environment: $($env:NDK_HOME)"
}
else {
    throw "NDK_HOME is not set! Pass -NDK_HOME or set environment variable NDK_HOME."
}

if (-not (Test-Path $env:NDK_HOME)) {
    throw "NDK_HOME path does not exist: $env:NDK_HOME"
}

Write-Host "`nUsing NDK path: $env:NDK_HOME"
Write-Host "=================================`n"

if ($IsWindows) {
    $host_tag = "windows-x86_64"
} elseif ($IsLinux) {
    $host_tag = "linux-x86_64"
} else {
    $host_tag = "darwin-x86_64"
}

$tc = Join-Path $env:NDK_HOME "toolchains/llvm/prebuilt/$host_tag"
$bin = Join-Path $tc "bin"
$sysroot = Join-Path $tc "sysroot"

$targets = @(
    @{ name = "aarch64-linux-android"; level = 21; dest = "aarch64" }
    @{ name = "x86_64-linux-android"; level = 21; dest = "x86_64" }
    @{ name = "i686-linux-android"; level = 21; dest = "i686" }
)

foreach ($t in $targets) {
    $arch = $t.name
    $level = $t.level
    $dest = $t.dest

    Write-Host "`n=============================="
    Write-Host "Building for $arch (API $level)..."
    Write-Host "==============================`n"

    if ($IsWindows) {
        $clang = Join-Path $bin "$($arch)$($level)-clang.cmd"
        $clangxx = Join-Path $bin "$($arch)$($level)-clang++.cmd"
        $ar = Join-Path $bin "llvm-ar.exe"
    } else {
        $clang = Join-Path $bin "$($arch)$($level)-clang"
        $clangxx = Join-Path $bin "$($arch)$($level)-clang++"
        $ar = Join-Path $bin "llvm-ar"
    }

    $env:CC = $clang
    $env:CXX = $clangxx
    $env:AR = $ar
    $env:CFLAGS = "--sysroot=$sysroot"
    $env:CXXFLAGS = "--sysroot=$sysroot"
    $env:ANDROID_API_LEVEL = "$level"
    $env:RUSTFLAGS = "-C linker=$clang"

    Write-Host "CC      = $env:CC"
    Write-Host "CXX     = $env:CXX"
    Write-Host "AR      = $env:AR"
    Write-Host "SYSROOT = $sysroot"

    cargo build --release --target "$arch"

    $baseSrc = "target/$arch/release/ark-elf"
    $dstDir  = "ark-elf/$dest"

    $srcExe  = "$baseSrc.exe"
    $srcNoExt = $baseSrc

    if (-not (Test-Path $dstDir)) {
        New-Item -ItemType Directory -Force -Path $dstDir | Out-Null
    }

    if (Test-Path $srcExe) {
        $src = $srcExe
    } elseif (Test-Path $srcNoExt) {
        $src = $srcNoExt
    } else {
        Write-Warning "Build output not found for $arch"
        continue
    }

    $ext = [System.IO.Path]::GetExtension($src)
    $dst = Join-Path $dstDir ("ark-elf" + $ext)

    Copy-Item $src $dst -Force
    Write-Host "Copied: $src -> $dst"
}

Write-Host "✅ All builds finished!"
