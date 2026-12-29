#!/usr/bin/env python3
"""Best-effort Cinnamon shortcut registration for Snipdraft region capture.

Adds or repairs a Cinnamon custom shortcut for Ctrl+Alt+S -> `snipdraft capture
--region` without a background daemon. Never overwrites a different command
that already owns Ctrl+Alt+S. Safe to run repeatedly.
"""

from __future__ import annotations

import ast
import re
import shlex
import shutil
import subprocess
import sys

ROOT_SCHEMA = "org.cinnamon.desktop.keybindings"
CUSTOM_SCHEMA = "org.cinnamon.desktop.keybindings.custom-keybinding"
CUSTOM_PATH = "/org/cinnamon/desktop/keybindings/custom-keybindings"
DESIRED_BINDING = "<Control><Alt>s"
SHORTCUT_NAME = "Snipdraft Region"


def run_gsettings(*args: str) -> subprocess.CompletedProcess[str] | None:
    try:
        return subprocess.run(
            ["gsettings", *args], text=True, capture_output=True, check=False
        )
    except FileNotFoundError:
        return None


def parse_array(text: str | None) -> list[str]:
    if text is None:
        return []
    match = re.search(r"\[.*\]", text.strip(), re.S)
    if not match:
        return []
    try:
        value = ast.literal_eval(match.group(0))
    except (SyntaxError, ValueError):
        return []
    return [item for item in value if isinstance(item, str)]


def parse_string(text: str | None) -> str:
    if text is None:
        return ""
    try:
        value = ast.literal_eval(text.strip())
    except (SyntaxError, ValueError):
        return text.strip().strip("'")
    return value if isinstance(value, str) else ""


def command_for_capture(binary: str | None = None) -> str:
    executable = binary or shutil.which("snipdraft") or "snipdraft"
    return f"{shlex.quote(executable)} capture --region"


def binding_matches(bindings: list[str]) -> bool:
    for binding in bindings:
        lowered = binding.lower()
        modifiers = re.findall(r"<([^>]+)>", lowered)
        key = re.sub(r"<[^>]+>", "", lowered)
        has_control = "control" in modifiers or "primary" in modifiers
        if has_control and "alt" in modifiers and key == "s":
            return True
    return False


def is_snipdraft_capture(command: str) -> bool:
    lowered = command.lower()
    return "snipdraft" in lowered and "capture" in lowered and "--region" in lowered


def is_snipdraft_command(command: str) -> bool:
    return "snipdraft" in command.lower()


def read_entries(custom_list: list[str]) -> list[dict[str, object]]:
    entries: list[dict[str, object]] = []
    for entry_id in custom_list:
        if entry_id == "__dummy__":
            continue
        path = f"{CUSTOM_PATH}/{entry_id}/"
        reference = f"{CUSTOM_SCHEMA}:{path}"
        result = run_gsettings("get", reference, "binding")
        if result is None or result.returncode != 0:
            continue
        name_result = run_gsettings("get", reference, "name")
        command_result = run_gsettings("get", reference, "command")
        entries.append(
            {
                "id": entry_id,
                "reference": reference,
                "name": parse_string(name_result.stdout if name_result else None),
                "command": parse_string(
                    command_result.stdout if command_result else None
                ),
                "bindings": parse_array(result.stdout),
            }
        )
    return entries


def set_field(reference: str, key: str, value: str) -> bool:
    result = run_gsettings("set", reference, key, value)
    return result is not None and result.returncode == 0


def main() -> int:
    schemas = run_gsettings("list-schemas")
    schema_names = (
        {line.strip() for line in schemas.stdout.splitlines()} if schemas else set()
    )
    if schemas is None or schemas.returncode != 0 or ROOT_SCHEMA not in schema_names:
        print("Cinnamon keybinding schema not found; skipping shortcut setup.")
        return 0

    root = run_gsettings("get", ROOT_SCHEMA, "custom-list")
    if root is None or root.returncode != 0:
        print("Could not read Cinnamon custom shortcuts; skipping.", file=sys.stderr)
        return 0
    custom_list = parse_array(root.stdout)
    entries = read_entries(custom_list)

    binary_override = sys.argv[1] if len(sys.argv) > 1 else None
    desired_command = command_for_capture(binary_override)
    matching = [entry for entry in entries if is_snipdraft_capture(str(entry["command"]))]
    conflicts = [entry for entry in entries if binding_matches(entry["bindings"])]  # type: ignore[arg-type]

    def conflict_message(entry: dict[str, object]) -> int:
        label = entry["name"] or entry["id"]
        print(
            f"Ctrl+Alt+S is already assigned to '{label}' ({entry['command']}); "
            "leaving it unchanged. Free that shortcut and run 'make install-shortcut' "
            "or add a Snipdraft Region shortcut manually.",
            file=sys.stderr,
        )
        return 1

    if matching:
        target = matching[0]
        other_conflicts = [entry for entry in conflicts if entry["id"] != target["id"]]
        if other_conflicts:
            return conflict_message(other_conflicts[0])
        changed = False
        if str(target["command"]) != desired_command:
            if not set_field(str(target["reference"]), "command", repr(desired_command)):
                return 1
            changed = True
        if not binding_matches(target["bindings"]):  # type: ignore[arg-type]
            if not set_field(str(target["reference"]), "binding", repr([DESIRED_BINDING])):
                return 1
            changed = True
        if changed:
            print(f"Updated Cinnamon shortcut Ctrl+Alt+S -> {desired_command}")
        else:
            print(f"Cinnamon shortcut Ctrl+Alt+S -> {desired_command} is already configured.")
        return 0

    if conflicts:
        conflict = conflicts[0]
        if is_snipdraft_command(str(conflict["command"])):
            if not set_field(str(conflict["reference"]), "command", repr(desired_command)):
                return 1
            print(f"Updated Snipdraft shortcut command to: {desired_command}")
            return 0
        return conflict_message(conflict)

    existing_ids = set(custom_list)
    index = 0
    while f"custom{index}" in existing_ids:
        index += 1
    entry_id = f"custom{index}"
    reference = f"{CUSTOM_SCHEMA}:{CUSTOM_PATH}/{entry_id}/"
    if not set_field(reference, "name", repr(SHORTCUT_NAME)):
        return 1
    if not set_field(reference, "command", repr(desired_command)):
        return 1
    if not set_field(reference, "binding", repr([DESIRED_BINDING])):
        return 1
    updated_list = list(custom_list)
    if entry_id not in updated_list:
        updated_list.append(entry_id)
    if not set_field(ROOT_SCHEMA, "custom-list", repr(updated_list)):
        return 1
    print(f"Installed Cinnamon shortcut Ctrl+Alt+S -> {desired_command}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
