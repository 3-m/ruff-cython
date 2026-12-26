from typing import NamedTuple

# Positive case: NamedTuple functional form
Point = NamedTuple("Point", [("x", int), ("y", int)])  # UP014

# Cython context: NamedTuple in module scope
Coord = NamedTuple("Coord", [("lat", float), ("lon", float)])  # UP014

# Should not fire: NamedTuple class syntax
class PointClass(NamedTuple):
    x: int
    y: int

class CoordClass(NamedTuple):
    lat: float
    lon: float

# cdef function using NamedTuple
cdef object cdef_named_tuple():
    BadTuple = NamedTuple("BadTuple", [("a", str)])  # UP014
    return BadTuple

# cpdef function
cpdef object cpdef_named_tuple():
    AnotherTuple = NamedTuple("Another", [("b", int)])  # UP014
    return AnotherTuple

# In cdef class
cdef class NamedTupleClass:
    cdef method(self):
        LocalTuple = NamedTuple("Local", [("c", float)])  # UP014
        return LocalTuple
    
    cpdef method2(self):
        ClassTuple = NamedTuple("ClassTuple", [("d", str)])  # UP014
        return ClassTuple
