"""Validate the bundled registry schema and release identity (Python 3.11+)."""
import json
from pathlib import Path
import sys
import tomllib

import jsonschema

root = Path(__file__).resolve().parents[1]
manifest = json.loads((root / ".tabularium").read_bytes())
schema = json.loads((root / "schemas/driver-manifest.schema.json").read_bytes())
jsonschema.validate(manifest, schema)
package = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
if manifest["version"] != package["version"] or manifest["executable"] != package["name"]:
    sys.exit("Cargo package and .tabularium disagree on executable or version")
if len(sys.argv) > 1 and sys.argv[1] != "v" + manifest["version"]:
    sys.exit("Expected tag v" + manifest["version"])
print("Validated", manifest["id"], manifest["version"])
