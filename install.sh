#!/bin/sh
# Creates a TypeType plugin project from this template: curl -fsSL <this file> | sh -s -- <agent> [folder]
set -eu

agent=${1:-}
dir=${2:-typetype-plugin}

case $agent in
  claude | codex | opencode | gemini | copilot) run=$agent ;;
  cursor) run="cursor ." ;;
  *)
    echo "Unknown agent: $agent. Use one of: claude, codex, opencode, gemini, cursor, copilot." >&2
    exit 1
    ;;
esac
command -v git > /dev/null 2>&1 || {
  echo "git is required." >&2
  exit 1
}
if [ -e "$dir" ]; then
  echo "$dir already exists." >&2
  exit 1
fi

git clone --quiet --depth 1 --branch main https://github.com/TypeType-Video/TypeType-Plugin-Template "$dir"
rm -rf "$dir/.git" "$dir/install.sh"
git -C "$dir" init --quiet

echo "Created $dir."
echo "Next: cd $dir && $run"
echo "Then ask, for example: Make a TypeType plugin for <site>."
