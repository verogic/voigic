"""Lists the licences of what a Rust workspace is built with, as markdown tables.

    python tools/list_licences.py <workspace folder>            the crates the workspace's programs link
    python tools/list_licences.py <workspace folder> --python <python> faster-whisper numpy
                                                                 and the Python packages those need

It reads what the packages say about themselves (`cargo metadata` and the Python package metadata);
it does not read licence texts and it is not legal advice. A licence it cannot read is shown as
UNKNOWN so it is looked at by a person.
"""

import argparse
import collections
import importlib.metadata as metadata
import json
import re
import subprocess
import sys


def rust_rows(workspace: str) -> list[tuple[str, str, str]]:
    """(name, version, licence) of every crate the workspace members use, members left out."""
    run = subprocess.run(
        ["cargo", "metadata", "--format-version", "1"],
        cwd=workspace,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    data = json.loads(run.stdout)
    members = set(data["workspace_members"])
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    seen: set[str] = set()
    todo = list(members)
    while todo:
        current = todo.pop()
        if current in seen:
            continue
        seen.add(current)
        for dependency in nodes[current]["deps"]:
            # Normal and build dependencies end up in a build; development ones do not.
            if any(kind["kind"] in (None, "build") for kind in dependency["dep_kinds"]):
                todo.append(dependency["pkg"])
    rows = [
        (
            packages[pid]["name"],
            packages[pid]["version"],
            packages[pid].get("license") or packages[pid].get("license_file") or "UNKNOWN",
        )
        for pid in seen
        if pid not in members
    ]
    return sorted(rows)


def python_rows(roots: list[str]) -> list[tuple[str, str, str]]:
    """(name, version, licence) of the given packages and everything they need, from the packages
    installed in the Python that runs this script."""
    seen: dict[str, metadata.Distribution] = {}
    todo = list(roots)
    while todo:
        name = re.split(r"[ ;<>=!~\[(]", todo.pop(), maxsplit=1)[0].lower().replace("_", "-")
        if name in seen:
            continue
        try:
            distribution = metadata.distribution(name)
        except metadata.PackageNotFoundError:
            continue
        seen[name] = distribution
        for requirement in distribution.requires or []:
            # A requirement that only applies with an extra or another platform is not followed.
            if "extra ==" in requirement:
                continue
            todo.append(requirement)
    rows = []
    for name, distribution in seen.items():
        info = distribution.metadata
        licence = info.get("License-Expression") or info.get("License") or ""
        if not licence or len(licence) > 80:
            classifiers = [c for c in (info.get_all("Classifier") or []) if c.startswith("License")]
            licence = "; ".join(c.split("::")[-1].strip() for c in classifiers) or "UNKNOWN"
        rows.append((name, distribution.version, licence))
    return sorted(rows)


def table(rows: list[tuple[str, str, str]]) -> str:
    lines = ["| Package | Version | Licence |", "|---|---|---|"]
    lines += [f"| {name} | {version} | {licence} |" for name, version, licence in rows]
    return "\n".join(lines)


def summary(rows: list[tuple[str, str, str]]) -> str:
    counts = collections.Counter(licence for _, _, licence in rows)
    return "\n".join(f"- {count} x {licence}" for licence, count in counts.most_common())


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("workspace")
    parser.add_argument("--python", help="the Python whose installed packages are listed")
    parser.add_argument("packages", nargs="*", help="Python packages to start from")
    arguments = parser.parse_args()

    print("## Rust crates\n")
    rows = rust_rows(arguments.workspace)
    print(summary(rows) + "\n")
    print(table(rows) + "\n")
    if arguments.python and arguments.packages:
        # Run the listing again with the requested Python, so its packages are the ones read.
        result = subprocess.run(
            [arguments.python, __file__, "--python-only", *arguments.packages],
            capture_output=True,
            text=True,
        encoding="utf-8",
            check=True,
        )
        print("## Python packages\n")
        print(result.stdout)
    return 0


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--python-only":
        python = python_rows(sys.argv[2:])
        print(summary(python) + "\n")
        print(table(python))
        sys.exit(0)
    sys.exit(main())
