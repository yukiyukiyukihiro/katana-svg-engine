"""Check the production dependency graph independently from V8-only test fixtures."""

import subprocess


def runtime_present(*flags: str) -> bool:
    packages = subprocess.check_output(
        ["cargo", "tree", "--locked", "-p", "katana-diagram-bridge",
         "-e", "normal,build", "--prefix", "none", *flags],
        text=True,
    ).splitlines()
    if not any(line.startswith("katana-diagram-bridge ") for line in packages):
        raise RuntimeError("Missing Diagram Bridge in dependency graph")
    return any(line.startswith(("katana-js-runtime ", "v8 ")) for line in packages)


if __name__ == "__main__":
    if not runtime_present():
        raise SystemExit("Default configuration lost embedded V8")
    if runtime_present("--no-default-features"):
        raise SystemExit("Host-only measurements still pull in embedded V8")
