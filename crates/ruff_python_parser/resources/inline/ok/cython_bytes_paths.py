# parse_options: {"mode": "cython"}
cdef extern from b"math.h":
    double sqrt(double)
cdef extern from rb"math.h":
    double cbrt(double)
include b"helpers.pxi"
include rb"helpers.pxi"
