@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1

if not exist ".\larp-launcher.exe" (
    >&2 echo larp-launcher.exe was not found next to this script.
    popd
    exit /b 1
)

for %%D in (".\appdata") do set "LMB_PORTABLE_APPDATA=%%~fD"
set "LOCALAPPDATA=%LMB_PORTABLE_APPDATA%\Local"
set "APPDATA=%LMB_PORTABLE_APPDATA%\Roaming"
set "TEMP=%LOCALAPPDATA%\Temp"
set "TMP=%TEMP%"

for %%D in ("%LOCALAPPDATA%" "%APPDATA%" "%TEMP%") do (
    if not exist "%%~D\." (
        mkdir "%%~D" || (
            popd
            exit /b 1
        )
    )
)

start "" /b /wait ".\larp-launcher.exe" %*
set "LMB_LAUNCH_EXIT=%ERRORLEVEL%"
popd
exit /b %LMB_LAUNCH_EXIT%
