# PowerShell wrapper for build-android.sh
# This ensures proper line endings and environment setup on Windows

Write-Host "🔧 Preparing Android build environment on Windows..." -ForegroundColor Cyan

# Check if running in PowerShell on Windows
if ($IsWindows -or $env:OS -match "Windows") {
    Write-Host "✅ Running on Windows" -ForegroundColor Green
    
    # Fix line endings in the bash script
    $scriptPath = Join-Path $PSScriptRoot "build-android.sh"
    
    if (Test-Path $scriptPath) {
        Write-Host "📝 Converting line endings to Unix format (LF)..." -ForegroundColor Yellow
        
        # Read the file and convert CRLF to LF
        $content = Get-Content $scriptPath -Raw
        $content = $content -replace "`r`n", "`n"
        
        # Write back with UTF-8 encoding and LF line endings
        $utf8NoBom = New-Object System.Text.UTF8Encoding $false
        [System.IO.File]::WriteAllText($scriptPath, $content, $utf8NoBom)
        
        Write-Host "✅ Line endings fixed" -ForegroundColor Green
    } else {
        Write-Host "❌ build-android.sh not found at: $scriptPath" -ForegroundColor Red
        exit 1
    }
    
    # Check for Cargo first
    $cargoFound = $false
    try {
        $cargoTest = & cargo --version 2>&1
        if ($LASTEXITCODE -eq 0) {
            $cargoFound = $true
            Write-Host "✅ Cargo found: $cargoTest" -ForegroundColor Green
        }
    } catch {
        # Cargo not found
    }
    
    if (-not $cargoFound) {
        Write-Host "❌ Cargo not found in Windows environment." -ForegroundColor Red
        Write-Host "Please install Rust for Windows from: https://rustup.rs/" -ForegroundColor Yellow
        Write-Host "Run: rustup-init.exe" -ForegroundColor Yellow
        exit 1
    }
    
    # Check for bash - prefer Git Bash over WSL for Windows builds
    $bashPaths = @(
        @{ Path = "C:\Program Files\Git\bin\bash.exe"; Type = "GitBash" },
        @{ Path = "C:\Program Files\Git\usr\bin\bash.exe"; Type = "GitBash" },
        @{ Path = "$env:ProgramFiles\Git\bin\bash.exe"; Type = "GitBash" },
        @{ Path = "$env:ProgramFiles\Git\usr\bin\bash.exe"; Type = "GitBash" },
        @{ Path = "C:\WINDOWS\system32\bash.exe"; Type = "WSL" }
    )
    
    $bashFound = $false
    $bashExe = $null
    $bashType = $null
    
    foreach ($bashInfo in $bashPaths) {
        if (Test-Path $bashInfo.Path) {
            $bashExe = $bashInfo.Path
            $bashType = $bashInfo.Type
            $bashFound = $true
            Write-Host "✅ Found bash at: $bashExe ($bashType)" -ForegroundColor Green
            break
        }
    }
    
    if (-not $bashFound) {
        Write-Host "❌ Bash not found. Please install Git for Windows." -ForegroundColor Red
        Write-Host "Download from: https://git-scm.com/download/win" -ForegroundColor Yellow
        exit 1
    }
    
    # Warn if using WSL without WSL Rust installation
    if ($bashType -eq "WSL") {
        Write-Host "⚠️  WARNING: Using WSL bash, but Cargo is installed in Windows." -ForegroundColor Yellow
        Write-Host "   This may cause issues. Consider either:" -ForegroundColor Yellow
        Write-Host "   1. Install Git for Windows (includes Git Bash) - RECOMMENDED" -ForegroundColor Cyan
        Write-Host "   2. Install Rust inside WSL: wsl -e bash -c 'curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh'" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Attempting to continue with WSL anyway..." -ForegroundColor Yellow
        Start-Sleep -Seconds 2
    }
    
    # Set ANDROID_NDK_HOME if not set (optional - script will auto-detect)
    if (-not $env:ANDROID_NDK_HOME) {
        Write-Host "⚠️  ANDROID_NDK_HOME not set. Script will attempt auto-detection." -ForegroundColor Yellow
    } else {
        Write-Host "✅ ANDROID_NDK_HOME: $env:ANDROID_NDK_HOME" -ForegroundColor Green
    }
    
    # Run the bash script
    Write-Host "`n🚀 Starting Android build..." -ForegroundColor Cyan
    Write-Host "=" * 60 -ForegroundColor DarkGray
    
    # Convert Windows path to appropriate format for bash
    $scriptDir = Split-Path -Parent $scriptPath
    $projectRoot = Split-Path -Parent $scriptDir
    
    if ($bashType -eq "WSL") {
        # WSL bash - convert to WSL path and set up PATH to include Windows executables
        $wslPath = $projectRoot -replace '\\', '/' -replace '^([A-Z]):', { "/mnt/$($_.Groups[1].Value.ToLower())" }
        Write-Host "🐧 Using WSL bash, changing to: $wslPath" -ForegroundColor Cyan
        
        # Try to make Windows cargo available in WSL
        $cargoPath = (Get-Command cargo).Source -replace '\\', '/' -replace '^([A-Z]):', { "/mnt/$($_.Groups[1].Value.ToLower())" }
        $cargoDir = Split-Path -Parent $cargoPath
        
        Write-Host "🔧 Adding Windows Cargo to PATH: $cargoDir" -ForegroundColor Yellow
        
        $wslCommand = "export PATH='$cargoDir':`$PATH && cd '$wslPath' && bash scripts/build-android.sh"
        & $bashExe -c $wslCommand
    } else {
        # Git Bash - use Unix-style path
        Write-Host "🪟 Using Git Bash for Windows" -ForegroundColor Cyan
        Push-Location $projectRoot
        & $bashExe "scripts/build-android.sh"
        Pop-Location
    }
    
    $exitCode = $LASTEXITCODE
    
    Write-Host "=" * 60 -ForegroundColor DarkGray
    
    if ($exitCode -eq 0) {
        Write-Host "`n✅ Build completed successfully!" -ForegroundColor Green
    } else {
        Write-Host "`n❌ Build failed with exit code: $exitCode" -ForegroundColor Red
        exit $exitCode
    }
    
} else {
    Write-Host "⚠️  This script is designed for Windows. On macOS/Linux, run build-android.sh directly." -ForegroundColor Yellow
    exit 1
}
