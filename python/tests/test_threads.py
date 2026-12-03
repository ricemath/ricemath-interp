"""Calls from 8 threads give the bits of the serial run, errors included."""

from __future__ import annotations

import struct
from concurrent.futures import ThreadPoolExecutor

import ricemath_interp as rm
from test_replay import Row, arguments, package_name, read_rows

# The C library has no state, each call makes its own detail struct, and ctypes releases the
# interpreter lock during a foreign call, so the calls really run at the same time.
REPEATS = 4
WORKERS = 8


def bits(value: object) -> object:
    """Return a comparable form of a result: floats become their 64-bit patterns."""
    if isinstance(value, rm.Gradient):
        value = (value.value, value.dx, value.dy)
    if isinstance(value, float):
        return struct.pack(">d", value)
    if isinstance(value, (list, tuple)):
        return tuple(bits(item) for item in value)
    return value


def call(row: Row) -> tuple:
    """Run one row and return its result bits or the class, status and name of its error."""
    try:
        return ("ok", bits(getattr(rm, package_name(row))(*arguments(row))))
    except rm.InterpError as error:
        return ("error", type(error), error.status, error.name)


def test_threads_equal_serial() -> None:
    """Given 8 threads, when every row runs 4 times, then every result equals the serial run."""
    rows, _ = read_rows()
    serial = [call(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        futures = [pool.submit(call, row) for _ in range(REPEATS) for row in rows]
        results = [future.result() for future in futures]
    for number, result in enumerate(results):
        assert result == serial[number % len(rows)], f"row {number % len(rows)} differs"
    assert len(results) == REPEATS * len(rows)
