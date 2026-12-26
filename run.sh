#!/bin/bash
# run.sh SCRIPT ARGS.. : runs a script of tools/ in Linux; from Git Bash on Windows, inside WSL (WSL_DISTRO names another distribution)
export MSYS_NO_PATHCONV=1; H="$(cd "$(dirname "$0")" && pwd)"
[[ "$(uname -s)" == Linux ]] && exec bash "$H/tools/$1" "${@:2}"
exec wsl.exe -d "${WSL_DISTRO:-Ubuntu-22.04}" -- bash "/mnt$H/tools/$1" "${@:2}"
