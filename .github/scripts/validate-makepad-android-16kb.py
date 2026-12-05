#!/usr/bin/env python3
"""Check ARM64 shared libraries and APK packaging for 16 KB Android devices."""

import struct
import sys
import zipfile
from pathlib import Path


PAGE_SIZE = 16 * 1024
ELF_HEADER = struct.Struct("<16sHHIQQQIHHHHHH")
ELF64_PROGRAM_HEADER = struct.Struct("<IIQQQQQQ")
PT_LOAD = 1
PT_GNU_RELRO = 0x6474E552
PF_W = 2
EM_AARCH64 = 183


def validate_elf(data, name):
    if len(data) < ELF_HEADER.size:
        raise ValueError(f"{name}: truncated ELF header")

    header = ELF_HEADER.unpack_from(data)
    ident, _, machine, _, _, phoff, _, _, _, phentsize, phnum, *_ = header
    if ident[:4] != b"\x7fELF" or ident[4:6] != b"\x02\x01":
        raise ValueError(f"{name}: expected a little-endian ELF64 shared library")
    if machine != EM_AARCH64:
        raise ValueError(f"{name}: expected AArch64 ELF, found machine type {machine}")
    if phentsize < ELF64_PROGRAM_HEADER.size or phnum == 0:
        raise ValueError(f"{name}: invalid ELF program header table")
    if phoff + phentsize * phnum > len(data):
        raise ValueError(f"{name}: truncated ELF program header table")

    loads = []
    relro_segments = []
    for index in range(phnum):
        offset = phoff + index * phentsize
        p_type, p_flags, p_offset, p_vaddr, _, _, p_memsz, p_align = (
            ELF64_PROGRAM_HEADER.unpack_from(data, offset)
        )
        if p_type == PT_LOAD:
            if p_align < PAGE_SIZE:
                raise ValueError(
                    f"{name}: LOAD segment {index} has 0x{p_align:x} alignment; "
                    "16 KB or greater is required"
                )
            if p_offset % p_align != p_vaddr % p_align:
                raise ValueError(f"{name}: LOAD segment {index} is not correctly aligned")
            loads.append((p_vaddr, p_vaddr + p_memsz, p_flags))
        elif p_type == PT_GNU_RELRO:
            relro_segments.append((p_vaddr, p_vaddr + p_memsz))

    if not loads:
        raise ValueError(f"{name}: no LOAD segments found")

    for relro_start, relro_end in relro_segments:
        for load_start, load_end, load_flags in loads:
            if load_start <= relro_start and relro_end <= load_end and load_flags & PF_W:
                if load_end > relro_end and relro_end % PAGE_SIZE:
                    raise ValueError(
                        f"{name}: writable data follows GNU_RELRO before a 16 KB boundary"
                    )
                break
        else:
            raise ValueError(f"{name}: GNU_RELRO is not contained in a writable LOAD segment")


def validate_apk(apk_path):
    with zipfile.ZipFile(apk_path) as apk:
        native_libs = [
            item
            for item in apk.infolist()
            if item.filename.startswith("lib/arm64-v8a/") and item.filename.endswith(".so")
        ]
        if not native_libs:
            raise ValueError("APK contains no ARM64 shared libraries")

        apk_path = Path(apk_path)
        for item in native_libs:
            validate_elf(apk.read(item), item.filename)
            if item.compress_type == zipfile.ZIP_STORED:
                with apk_path.open("rb") as stream:
                    stream.seek(item.header_offset)
                    local_header = stream.read(30)
                if len(local_header) != 30:
                    raise ValueError(f"{item.filename}: truncated ZIP local header")
                if local_header[:4] != b"PK\x03\x04":
                    raise ValueError(f"{item.filename}: invalid ZIP local header")
                name_length, extra_length = struct.unpack_from("<HH", local_header, 26)
                data_offset = item.header_offset + 30 + name_length + extra_length
                if data_offset % PAGE_SIZE:
                    raise ValueError(
                        f"{item.filename}: uncompressed APK entry is not 16 KB aligned"
                    )

    print(f"16 KB compatibility verified for {len(native_libs)} ARM64 shared library(ies).")


def main(argv):
    if len(argv) != 2:
        raise ValueError("usage: validate-makepad-android-16kb.py APK")
    validate_apk(argv[1])


if __name__ == "__main__":
    try:
        main(sys.argv)
    except (OSError, ValueError, zipfile.BadZipFile, struct.error) as error:
        print(f"16 KB Android compatibility check failed: {error}", file=sys.stderr)
        raise SystemExit(1)
