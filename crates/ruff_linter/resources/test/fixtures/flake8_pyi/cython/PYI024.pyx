# PYI024: collections-named-tuple
import collections
import typing
from collections import namedtuple

# Python baseline - reported
def py_func():
    return collections.namedtuple("Point", ["x", "y"])  # PYI024

# Cdef function - reported
cdef object cdef_func():
    return namedtuple("Point", ["x", "y"])  # PYI024

# Cpdef function - reported
cpdef object cpdef_func():
    return collections.namedtuple("Point", ["x", "y"])  # PYI024

# Cdef class - reported
cdef class Holder:
    def method(self):
        return namedtuple("Point", ["x", "y"])  # PYI024

    cdef object c_method(self):
        return collections.namedtuple("Point", ["x", "y"])  # PYI024

# Module-level - reported
Point = collections.namedtuple("Point", ["x", "y"])  # PYI024

# Negative case: `typing.NamedTuple`
Other = typing.NamedTuple("Other", [("x", int), ("y", int)])
