# `cdef` functions and extension types are separated like `def` and `class`.
from libc.math cimport sqrt
cdef double norm(double x, double y):
    return sqrt(x * x + y * y)
cpdef int twice(int x):
    return 2 * x
cdef class Point:
    cdef double x
    cdef double y
    cdef double length(self):
        return norm(self.x, self.y)
    cpdef void scale(self, double factor):
        self.x *= factor
origin = Point()
cdef int answer():
    return 42
    # trailing comment
value = 1


# Blank lines after a block are counted from the trailing comment on its last line.
cdef:
    int width  # columns


height = 1
cdef extern from "math.h":
    double cos(double)  # radians


cdef enum Color:
    RED  # first

total = 1

# Other declarations keep the blank lines they were written with.
cdef struct Size:
    int width
cdef struct Shape:
    Size size

cdef enum Mode:
    FAST
