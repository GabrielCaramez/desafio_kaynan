@echo off
REM Script para compilar e executar o projeto (Windows)

setlocal enabledelayedexpansion

echo.
echo ==========================================
echo Desafio Estruturas de Dados - Rust
echo ==========================================
echo.

REM Verificar se cargo está instalado
where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo.
    echo [ERRO] Rust nao esta instalado!
    echo Visite: https://www.rust-lang.org/tools/install
    echo.
    pause
    exit /b 1
)

echo [OK] Rust encontrado
echo.

REM Verificar se link.exe está disponível
where link.exe >nul 2>nul
if %errorlevel% neq 0 (
    echo.
    echo [AVISO] MSVC linker nao encontrado!
    echo Instalando Visual C++ Build Tools...
    echo Visite: https://visualstudio.microsoft.com/visual-cpp-build-tools/
    echo.
    echo Se o problema persistir, use GNU Toolchain:
    echo   rustup default stable-gnu
    echo.
)

echo Limpando builds anteriores...
cargo clean

echo.
echo Compilando projeto...
cargo build --release

if %errorlevel% neq 0 (
    echo.
    echo [ERRO] Compilacao falhou!
    echo.
    pause
    exit /b 1
)

echo.
echo Executando testes...
cargo test

echo.
echo ==========================================
echo [OK] Compilacao e testes concluidos!
echo ==========================================
echo.
echo Para executar o programa:
echo   cargo run --release
echo.
echo Para executar em modo debug:
echo   cargo run
echo.
pause
