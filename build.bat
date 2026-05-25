@echo off
REM Multi-platform Rust build script using Docker (Windows)

setlocal enabledelayedexpansion

echo Starting multi-platform Rust build...
echo Building for: Linux (x86_64), Windows (x86_64)
echo.

REM Create dist directory
if not exist "dist" mkdir dist

REM Run Docker build
echo Building Docker image...
docker build -t rust-reverse-proxy-builder:latest .

if errorlevel 1 (
    echo Docker build failed!
    exit /b 1
)

REM Create container and extract binaries
echo Extracting binaries from container...
for /f "tokens=*" %%i in ('docker create rust-reverse-proxy-builder:latest') do set CONTAINER_ID=%%i

docker cp %CONTAINER_ID%:/app/dist/. ./dist/
docker rm %CONTAINER_ID%

echo.
echo Build complete!
echo Output binaries in .\dist\
dir dist\

endlocal
