# Cython reads a header name as text even when it is written as a byte string. The formatter keeps
# the name as written.
cdef extern from b"math.h":  # Trailing comment.
    double sqrt(double)


cdef extern from rb"math.h":
    double cbrt(double)


def root(double value):
    return sqrt(value) + cbrt(value)
