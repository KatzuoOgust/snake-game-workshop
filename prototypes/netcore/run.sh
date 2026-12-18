#!/usr/bin/env bash
# Run the .NET snake game in the terminal.
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v dotnet >/dev/null 2>&1; then
    echo "error: dotnet SDK not found (install from https://dotnet.microsoft.com)" >&2
    exit 1
fi

exec dotnet run "$@"
