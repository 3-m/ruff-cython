# not-applicable(cdef): rule scope "Checks for subclasses of `collections.namedtuple` or `typing.NamedTuple`"
# not-applicable(cpdef): rule scope "Checks for subclasses of `collections.namedtuple` or `typing.NamedTuple`"
# not-applicable(cdef class): cython error "First base of 'Bad' is not an extension type"

from collections import namedtuple
from typing import NamedTuple

# Python baseline: regular class inheriting from namedtuple without __slots__
class Bad(namedtuple("Base", ["x"])):  # SLOT002
    pass

# Also bad: typing.NamedTuple
class AlsoBad(NamedTuple("Base", [("y", int)])):  # SLOT002
    pass

# OK: has slots
class Good(namedtuple("Base", ["x"])):
    __slots__ = ("z",)

# Negative: not a namedtuple subclass
class NotNT:
    pass
