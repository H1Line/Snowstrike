"""Export one universal Godot macOS app and inspect its ZIP before distribution."""
from __future__ import annotations

import os
import plistlib
import struct
import sys
import zipfile
from pathlib import Path

archive = Path(sys.argv[1] if len(sys.argv) > 1 else "Build/Snowstrike-macOS.zip")
notes = Path("MACOS.md").read_text(encoding="utf-8")
notes_member = "README-macOS.txt"
legal_sources = [
    ("Godot-License.txt", Path(sys.argv[2]) if len(sys.argv) > 2 else None),
    ("Godot-Notices.txt", Path(sys.argv[3]) if len(sys.argv) > 3 else None),
]
legal_docs = {
    name: path.read_bytes()
    for name, path in legal_sources
    if path is not None and path.is_file()
}
if len(legal_docs) != 2:
    raise SystemExit("Pass Godot LICENSE.txt and COPYRIGHT.txt to include the legal notices")

def inspect(path: Path) -> None:
    with zipfile.ZipFile(path, "r") as package:
        members = {member.filename: member for member in package.infolist()}
        prefix = "Snowstrike.app/"
        executable_suffix = "/Contents/MacOS/Snowstrike"
        binaries = [name for name in members if name.startswith(prefix) and name.endswith(executable_suffix)]
        if len(binaries) != 1:
            raise SystemExit(f"Expected one app executable, found {len(binaries)}")
        plist_name = prefix + "Contents/Info.plist"
        plist = plistlib.loads(package.read(plist_name))
        executable_name = prefix + "Contents/MacOS/" + plist["CFBundleExecutable"]
        if executable_name not in members or members[executable_name].external_attr >> 16 & 0o111 != 0o111:
            raise SystemExit("The executable is missing the executable file flag")
        pck = prefix + "Contents/Resources/Snowstrike.pck"
        if pck not in members:
            raise SystemExit("Embedded Godot PCK is missing")
        if plist.get("CFBundleIdentifier") != "game.snowstrike.client":
            raise SystemExit("Unexpected bundle identifier")
        if plist.get("LSMinimumSystemVersionByArchitecture") != {"arm64": "13.00", "x86_64": "11.00"}:
            raise SystemExit("Unexpected macOS minimum versions")
        data = package.read(executable_name)
        if struct.unpack_from(">I", data)[0] != 0xCAFEBABE:
            raise SystemExit("App executable is not a universal Mach-O")
        count = struct.unpack_from(">I", data, 4)[0]
        archs = set()
        for index in range(count):
            cpu, _subtype, offset, _size, _align = struct.unpack_from(">IIIII", data, 8 + index * 20)
            archs.add({0x0100000C: "arm64", 0x01000007: "x86_64"}.get(cpu, hex(cpu)))
            magic = struct.unpack_from("<I", data, offset)[0]
            if magic != 0xFEEDFACF:
                raise SystemExit("Unexpected Mach-O slice")
            header = struct.unpack_from("<IiiIIIII", data, offset)
            command_count = header[4]
            command_offset = offset + 32
            signature = None
            for _ in range(command_count):
                command, command_size = struct.unpack_from("<II", data, command_offset)
                if command & 0x7FFFFFFF == 0x1D:
                    data_offset, data_size = struct.unpack_from("<II", data, command_offset + 8)
                    signature = data[offset + data_offset : offset + data_offset + data_size]
                    break
                command_offset += command_size
            if signature is None or struct.unpack_from(">I", signature)[0] != 0xFADE0CC0:
                raise SystemExit("A universal architecture is missing its embedded code signature")
            blob_count = struct.unpack_from(">I", signature, 8)[0]
            directories = []
            for slot in range(blob_count):
                blob_type, blob_offset = struct.unpack_from(">II", signature, 12 + slot * 8)
                if blob_type == 0 and struct.unpack_from(">I", signature, blob_offset)[0] == 0xFADE0C02:
                    directories.append(struct.unpack_from(">I", signature, blob_offset + 12)[0])
            if not directories or any(not flags & 0x2 for flags in directories):
                raise SystemExit("Expected an ad hoc CodeDirectory on each architecture")
        if archs != {"arm64", "x86_64"}:
            raise SystemExit(f"Expected Apple Silicon and Intel, found {archs}")
        if notes_member in members and package.read(notes_member).decode("utf-8") != notes:
            raise SystemExit("macOS instructions changed inside the archive")
        for name, expected in legal_docs.items():
            if name not in members or package.read(name) != expected:
                raise SystemExit(f"Godot legal notice missing or out of date: {name}")
        print(f"PASS universal architectures {sorted(archs)} · embedded app · executable permissions · ad hoc signature · Godot legal notices")
        print(f"Minimum macOS arm64 {plist['LSMinimumSystemVersionByArchitecture']['arm64']} · Intel {plist['LSMinimumSystemVersionByArchitecture']['x86_64']}")

def attach_readme(path: Path) -> None:
    temp = path.with_suffix(".tmp.zip")
    with zipfile.ZipFile(path, "r") as source, zipfile.ZipFile(temp, "w", allowZip64=True) as result:
        for member in source.infolist():
            if member.filename in {notes_member, *legal_docs}:
                continue
            result.writestr(member, source.read(member.filename), compress_type=member.compress_type)
        result.writestr(notes_member, notes.encode("utf-8"), compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
        for name, contents in legal_docs.items():
            result.writestr(name, contents, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    os.replace(temp, path)

if not archive.is_file():
    raise SystemExit(f"Export not found: {archive}")
with zipfile.ZipFile(archive, "r") as package:
    names = {member.filename for member in package.infolist()}
if notes_member not in names or any(name not in names for name in legal_docs):
    attach_readme(archive)
inspect(archive)
print(f"PASS {archive.resolve()} · {archive.stat().st_size:,} bytes")
