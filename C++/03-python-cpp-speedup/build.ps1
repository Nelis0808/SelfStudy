# build.ps1 - compiles speed_demo.cpp into a Python-importable module.
$ErrorActionPreference = "Stop"

$python = $env:PYTHON
if (-not $python) {
    $pythonCommand = Get-Command python -ErrorAction Stop
    $python = $pythonCommand.Source
}
$pybindCheck = & $python -c "import pybind11" 2>&1
if ($LASTEXITCODE -ne 0) {
    throw "pybind11 is not installed for $python. Install it with '$python -m pip install pybind11' or set PYTHON to another Python executable."
}
$pybindIncludes = (& $python -m pybind11 --includes) -split "\s+" | Where-Object { $_ }
$extensionSuffix = (& $python -c "import sysconfig; print(sysconfig.get_config_var('EXT_SUFFIX'))").Trim()
$libraryDirectory = (& $python -c "import sysconfig; print(sysconfig.get_config_var('LIBDIR'))").Trim()
$libraryName = (& $python -c "import sysconfig; print(sysconfig.get_config_var('LDLIBRARY'))").Trim()
$libraryName = $libraryName -replace '^lib', '' -replace '\.dll\.a$', ''
$output = "speed_demo$extensionSuffix"

Write-Host "Compiling speed_demo.cpp..."
& g++ -O3 -Wall -shared -std=c++17 @pybindIncludes src/speed_demo.cpp -o $output "-L$libraryDirectory" "-l$libraryName"
if ($LASTEXITCODE -ne 0) {
    throw "g++ failed with exit code $LASTEXITCODE"
}

Write-Host "Done. Built: $output"
Write-Host "Run the benchmark with: python benchmark.py"
