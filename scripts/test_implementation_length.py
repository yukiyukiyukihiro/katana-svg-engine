"""SVG 側の行数検査に変更中の移植元も含まれることを確認する。"""
from __future__ import annotations

from contextlib import redirect_stdout
from hashlib import sha256
from io import StringIO
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import implementation_length as lengths


class SourceInventory(unittest.TestCase):
    def test_local_vendor_modules_match_the_manifest(self) -> None:
        directory = lengths.VENDOR
        info = json.loads((directory / "PROVENANCE.json").read_bytes())
        upstream = {record["destination"] for record in info["files"]}
        local = {record["destination"] for record in info["localFiles"]}
        self.assertEqual(len(local), len(info["localFiles"]))
        actual = {path.relative_to(directory).as_posix() for path in directory.rglob("*.rs")}
        self.assertEqual(actual, upstream | local)
        external = lengths.external_sources()
        for record in info["localFiles"]:
            with self.subTest(path=record["destination"]):
                path = directory / record["destination"]
                self.assertNotIn(path, external)
                data = path.read_bytes()
                self.assertEqual(len(data), record["bytes"])
                self.assertEqual(sha256(data).hexdigest(), record["sha256"])


class AdaptedSource(unittest.TestCase):
    def setUp(self) -> None:
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        vendor = self.root / "vendor/svg-engine"
        vendor.mkdir(parents=True)
        self.enterContext(patch.object(lengths, "ROOT", self.root))
        self.enterContext(patch.object(lengths, "VENDOR", vendor))
        self.source = vendor / "module.rs"
        inventory = {"files": [{"destination": "module.rs"}], "localFiles": []}
        (vendor / "PROVENANCE.json").write_text(json.dumps(inventory), encoding="utf8")
        self.git("init", "-q")
        self.write_lines(1)
        self.git("add", ".")

    def git(self, *args: str) -> None:
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def write_lines(self, count: int) -> None:
        self.source.write_text("use std::fmt;\n" * count, encoding="utf8")

    def check_result(self, mode: str, expected: int) -> None:
        output = StringIO()
        with redirect_stdout(output):
            self.assertEqual(lengths.main(["--mode", mode]), expected)
        if expected:
            self.assertIn("module.rs: 201 lines (limit 200)", output.getvalue())

    def test_changed_detects_stale_local_record_even_at_same_length(self) -> None:
        source = self.source.read_bytes()
        record = {"destination": self.source.name, "bytes": len(source), "sha256": sha256(source).hexdigest()}
        path = self.source.parent / "PROVENANCE.json"
        path.write_text(json.dumps({"files": [], "localFiles": [record]}), encoding="utf8")
        self.check_result("changed", 0)
        self.source.write_bytes(source.replace(b"fmt", b"net"))
        with self.assertRaisesRegex(ValueError, "provenance disagree"):
            self.check_result("changed", 0)

    def test_full_requires_original_bytes_to_classify_an_external_source(self) -> None:
        self.write_lines(201)
        data = self.source.read_bytes()
        record = {"destination": self.source.name, "sourceBytes": len(data), "sourceSha256": sha256(data).hexdigest()}
        path = self.source.parent / "PROVENANCE.json"
        path.write_text(json.dumps({"files": [record], "localFiles": []}), encoding="utf8")
        self.check_result("full", 0)

        changed = data.replace(b"fmt", b"net")
        self.source.write_bytes(changed)
        with self.assertRaisesRegex(ValueError, "missing from localFiles"):
            lengths.main(["--mode", "full"])

        local = {"destination": self.source.name, "bytes": len(changed), "sha256": sha256(changed).hexdigest()}
        path.write_text(json.dumps({"files": [record], "localFiles": [local]}), encoding="utf8")
        self.check_result("full", 1)

    def test_changed_includes_adapted_upstream_file(self) -> None:
        self.write_lines(200)
        self.check_result("changed", 0)
        self.write_lines(201)
        self.check_result("changed", 1)

    def test_staged_checks_the_index_even_when_the_working_copy_is_shorter(self) -> None:
        self.write_lines(201)
        self.git("add", ".")
        self.write_lines(200)
        self.check_result("staged", 1)
        self.git("add", ".")
        self.check_result("staged", 0)
