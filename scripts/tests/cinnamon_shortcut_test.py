#!/usr/bin/env python3
"""Tests for scripts/install-cinnamon-shortcut.py using a fake gsettings."""

from __future__ import annotations

import ast
import json
import os
import pathlib
import shlex
import stat
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "install-cinnamon-shortcut.py"
ROOT_SCHEMA = "org.cinnamon.desktop.keybindings"
CUSTOM_SCHEMA = "org.cinnamon.desktop.keybindings.custom-keybinding"


FAKE_GSETTINGS = """#!/usr/bin/env python3
import json
import os
import sys

path = os.environ["FAKE_GSETTINGS"]
with open(path, encoding="utf-8") as fh:
    state = json.load(fh)
args = sys.argv[1:]
if not args:
    raise SystemExit(2)
if args[0] == "list-schemas":
    for schema in state["schemas"]:
        print(schema)
    raise SystemExit(0)
if args[0] in ("get", "set") and len(args) >= 3:
    reference, key = args[1], args[2]
    storage = reference + "\\x1f" + key
    if args[0] == "get":
        if storage not in state["values"]:
            raise SystemExit(1)
        print(state["values"][storage])
        raise SystemExit(0)
    if len(args) != 4:
        raise SystemExit(2)
    state["values"][storage] = args[3]
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(state, fh)
    raise SystemExit(0)
raise SystemExit(2)
"""


def make_env(root: pathlib.Path, state: dict[str, object]) -> tuple[dict[str, str], pathlib.Path]:
    bin_dir = root / "bin"
    bin_dir.mkdir()
    gsettings = bin_dir / "gsettings"
    gsettings.write_text(FAKE_GSETTINGS, encoding="utf-8")
    gsettings.chmod(gsettings.stat().st_mode | stat.S_IEXEC)
    snipdraft = bin_dir / "snipdraft"
    snipdraft.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
    snipdraft.chmod(snipdraft.stat().st_mode | stat.S_IEXEC)
    state_path = root / "state.json"
    state_path.write_text(json.dumps(state), encoding="utf-8")
    env = os.environ.copy()
    env["PATH"] = f"{bin_dir}:{env.get('PATH', '')}"
    env["FAKE_GSETTINGS"] = str(state_path)
    return env, state_path


def run_script(env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run([sys.executable, str(SCRIPT)], env=env, text=True, capture_output=True)


def values(state: dict[str, object]) -> dict[str, str]:
    return dict(state["values"])  # type: ignore[arg-type]


def entry_ref(entry_id: str) -> str:
    return f"{CUSTOM_SCHEMA}:/org/cinnamon/desktop/keybindings/custom-keybindings/{entry_id}/"


def kv(reference: str, key: str) -> str:
    return reference + "\x1f" + key


def base_state(entries: dict[str, dict[str, str]], custom_list: str = "@as []") -> dict[str, object]:
    state: dict[str, object] = {
        "schemas": [
            ROOT_SCHEMA,
            CUSTOM_SCHEMA,
            "org.cinnamon.desktop.keybindings.media-keys",
        ],
        "values": {
            kv(ROOT_SCHEMA, "custom-list"): custom_list,
        },
    }
    for entry_id, fields in entries.items():
        reference = entry_ref(entry_id)
        for key, value in fields.items():
            state["values"][kv(reference, key)] = value  # type: ignore[index]
    return state


def test_adds_shortcut_and_is_idempotent() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        env, state_path = make_env(root, base_state({}))
        result = run_script(env)
        assert result.returncode == 0, result.stderr
        state = json.loads(state_path.read_text())
        vals = values(state)
        assert vals[kv(ROOT_SCHEMA, "custom-list")] == "['custom0']"
        ref = entry_ref("custom0")
        assert vals[kv(ref, "name")] == "'Snipdraft Region'"
        assert "capture --region" in vals[kv(ref, "command")]
        assert vals[kv(ref, "binding")] == "['<Control><Alt>s']"
        again = run_script(env)
        assert again.returncode == 0
        state = json.loads(state_path.read_text())
        assert values(state)[kv(ROOT_SCHEMA, "custom-list")] == "['custom0']"


def test_updates_existing_snipdraft_capture_binding() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        state = base_state(
            {
                "custom0": {
                    "name": "'Snipdraft Region'",
                    "command": "'/old/snipdraft capture --region'",
                    "binding": "['<Super>s']",
                }
            },
            "['custom0']",
        )
        env, state_path = make_env(root, state)
        result = run_script(env)
        assert result.returncode == 0, result.stderr
        vals = values(json.loads(state_path.read_text()))
        ref = entry_ref("custom0")
        assert vals[kv(ref, "binding")] == "['<Control><Alt>s']"
        assert "capture --region" in vals[kv(ref, "command")]


def test_repairs_snipdraft_that_owns_desired_binding() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        state = base_state(
            {
                "custom0": {
                    "name": "'Snipdraft'",
                    "command": "'/usr/local/bin/snipdraft'",
                    "binding": "['<Control><Alt>s']",
                }
            },
            "['custom0']",
        )
        env, state_path = make_env(root, state)
        result = run_script(env)
        assert result.returncode == 0, result.stderr
        vals = values(json.loads(state_path.read_text()))
        ref = entry_ref("custom0")
        assert vals[kv(ref, "command")].endswith("snipdraft capture --region'")
        assert vals[kv(ref, "binding")] == "['<Control><Alt>s']"


def test_binary_path_with_spaces_is_quoted() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        env, state_path = make_env(root, base_state({}))
        binary = str(root / "my apps" / "snipdraft")
        result = subprocess.run(
            [sys.executable, str(SCRIPT), binary],
            env=env,
            text=True,
            capture_output=True,
        )
        assert result.returncode == 0, result.stderr
        vals = values(json.loads(state_path.read_text()))
        ref = entry_ref("custom0")
        stored = ast.literal_eval(vals[kv(ref, "command")])
        assert stored == f"{shlex.quote(binary)} capture --region"


def test_conflict_is_left_untouched() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        state = base_state(
            {
                "custom0": {
                    "name": "'Other app'",
                    "command": "'/usr/bin/xterm'",
                    "binding": "['<Control><Alt>s']",
                }
            },
            "['custom0']",
        )
        env, state_path = make_env(root, state)
        result = run_script(env)
        assert result.returncode == 1
        assert "already assigned" in result.stderr
        after = json.loads(state_path.read_text())
        assert values(after) == values(state)


def test_non_cinnamon_exits_cleanly() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        state = {
            "schemas": ["org.gnome.desktop.interface"],
            "values": {},
        }
        env, state_path = make_env(root, state)
        result = run_script(env)
        assert result.returncode == 0
        assert "Cinnamon keybinding schema not found" in result.stdout
        assert json.loads(state_path.read_text()) == state


def main() -> int:
    tests = [
        test_adds_shortcut_and_is_idempotent,
        test_updates_existing_snipdraft_capture_binding,
        test_repairs_snipdraft_that_owns_desired_binding,
        test_binary_path_with_spaces_is_quoted,
        test_conflict_is_left_untouched,
        test_non_cinnamon_exits_cleanly,
    ]
    for test in tests:
        test()
        print(f"ok {test.__name__}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
