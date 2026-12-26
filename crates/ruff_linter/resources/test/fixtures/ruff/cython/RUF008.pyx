# RUF008: mutable-dataclass-default

from dataclasses import dataclass, field
from typing import ClassVar

# Python context: should trigger on mutable defaults
@dataclass
class PythonMutable:
    mutable_list: list[int] = []  # RUF008
    mutable_dict: dict[str, int] = {}  # RUF008

# Python context: should NOT trigger (proper defaults)
@dataclass
class PythonProper:
    correct: list[int] = field(default_factory=list)
    class_var: ClassVar[list[int]] = []

# Cython context: cdef class with dataclass and mutable default
@dataclass
cdef class CythonDataclass:
    data: list[int] = []  # RUF008

# Regular Python class with dataclass in Cython context
@dataclass
class CythonPythonClass:
    py_list: list[int] = []  # RUF008
    py_dict: dict[str, int] = {}  # RUF008

# No diagnostic: immutable defaults or field()
@dataclass
class NoError:
    immutable: tuple[int, ...] = ()
    with_factory: list[int] = field(default_factory=list)
    none_default: list[int] = None  # None is safe

# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."
