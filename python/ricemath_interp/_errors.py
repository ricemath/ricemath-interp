"""Exceptions that carry the status code and the detail of a failed C call."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ._native import LIB

if TYPE_CHECKING:
    from ._native import Detail

# Bits of `detail.set`: attribute name by flag value.
_FLAGS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class InterpError(Exception):
    """Base class of every error of the C library."""

    kind_number = 0

    def __init__(self, status: int, detail: Detail) -> None:
        """Keep the status code and copy the detail fields that the call set."""
        self.status = status
        self.kind = status & 255
        self.kind_name = (LIB.rm_interp_error_kind_name(status) or b"unknown").decode()
        self.name = detail.field.decode(errors="replace")
        self.reason = detail.reason.decode(errors="replace")
        self.position = (status >> 8) - 1 if status >= 256 else None
        for flag, attr in _FLAGS:
            setattr(self, attr, getattr(detail, attr) if detail.set & flag else None)
        super().__init__(f"{self.kind_name}: {self.name} {self.reason}".strip())


def _make(number: int, name: str, *bases: type) -> type[InterpError]:
    return type(name, (InterpError, *bases), {"kind_number": number})


# Kind number -> class. Input faults are ValueError, a failed result is ArithmeticError.
TooFewPointsError = _make(1, "TooFewPointsError", ValueError)
NotIncreasingError = _make(2, "NotIncreasingError", ValueError)
NotFiniteError = _make(3, "NotFiniteError", ValueError)
LengthMismatchError = _make(4, "LengthMismatchError", ValueError)
BufferTooShortError = _make(5, "BufferTooShortError", ValueError)
InvalidInputError = _make(6, "InvalidInputError", ValueError)
OutsideGridError = _make(7, "OutsideGridError", ValueError)
OutOfRangeError = _make(8, "OutOfRangeError", ArithmeticError)
NullPointerError = _make(9, "NullPointerError", ValueError)
PanicError = _make(10, "PanicError", RuntimeError)
UnknownError = _make(11, "UnknownError")

_BY_KIND = {cls.kind_number: cls for cls in InterpError.__subclasses__()}


def check(code: int, detail: Detail) -> None:
    """Raise the error class of `code` when the C call failed."""
    if code:
        raise _BY_KIND.get(code & 255, UnknownError)(code, detail)
