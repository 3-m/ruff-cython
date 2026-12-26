# parse_options: {"mode": "cython"}
cpdef extern from "math.h":
    double sin(double)
cpdef import from "math.h":
    double cos(double)
