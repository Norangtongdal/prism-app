"""Symlink-safe, owner-only file primitives for the release run directory.

Every helper refuses symlinks (``O_NOFOLLOW`` plus the per-component lstat
check from ``bump_ios_build_number``) and creates new files exclusively with
owner-only permissions, so a pre-planted path can neither redirect a write
nor be read through. Paths must stay inside their stated base directory.
"""

from __future__ import annotations

import os
import stat
import sys
from pathlib import Path
from typing import BinaryIO

sys.path.insert(0, str(Path(__file__).resolve().parent))

from bump_ios_build_number import BumpError, check_symlink_components  # noqa: E402

DIR_MODE = 0o700
FILE_MODE = 0o600
_EXCL_FLAGS = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW


class UnsafePathError(BumpError):
    """A path is a symlink, escapes its base, or has the wrong file type."""


def inside(path: Path, base: Path) -> None:
    """Refuse ``path`` unless it lies under ``base`` with no symlinked part."""
    try:
        relative = path.relative_to(base)
    except ValueError:
        raise UnsafePathError(f"{path}: escapes {base}") from None
    if ".." in relative.parts:
        raise UnsafePathError(f"{path}: '..' component refused")
    try:
        check_symlink_components(path, base)
    except BumpError as error:
        raise UnsafePathError(str(error)) from None


def is_real_dir(path: Path) -> bool:
    """True only for an existing directory that is not a symlink."""
    try:
        return stat.S_ISDIR(os.lstat(path).st_mode)
    except FileNotFoundError:
        return False


def private_dir(path: Path, base: Path) -> Path:
    """Create (or accept) a real owner-only directory under ``base``."""
    inside(path, base)
    path.mkdir(parents=True, exist_ok=True, mode=DIR_MODE)
    inside(path, base)
    if not is_real_dir(path):
        raise UnsafePathError(f"{path}: not a real directory")
    os.chmod(path, DIR_MODE)
    return path


def write_private(path: Path, data: bytes) -> None:
    """Create a new owner-only file; an existing path (or symlink) is refused."""
    fd = os.open(path, _EXCL_FLAGS, FILE_MODE)
    with os.fdopen(fd, "wb") as stream:
        stream.write(data)
        stream.flush()
        os.fsync(stream.fileno())


def open_private_log(path: Path) -> int:
    """Exclusive owner-only log file descriptor (the caller closes it)."""
    return os.open(path, _EXCL_FLAGS, FILE_MODE)


def open_regular(path: Path) -> BinaryIO:
    """Open a regular, non-symlink file for binary reading."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    except OSError as error:
        raise UnsafePathError(f"{path}: cannot open safely ({error.strerror})") from None
    stream = os.fdopen(fd, "rb")
    if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
        stream.close()
        raise UnsafePathError(f"{path}: not a regular file")
    return stream


def read_regular(path: Path, limit: int, tail: bool = False) -> bytes:
    """Read a regular, non-symlink file of at most ``limit`` bytes.

    With ``tail`` an oversized file yields only its last ``limit`` bytes.
    """
    with open_regular(path) as stream:
        size = os.fstat(stream.fileno()).st_size
        if size > limit:
            if not tail:
                raise UnsafePathError(f"{path}: larger than {limit} bytes")
            stream.seek(size - limit)
        return stream.read(limit)


def sanitize(text: str, limit: int = 500) -> str:
    """Strip control characters (terminal escapes) and bound the length."""
    clean = "".join(ch for ch in text if ch in "\n\t" or ch.isprintable())
    return clean if len(clean) <= limit else clean[:limit] + "…"
