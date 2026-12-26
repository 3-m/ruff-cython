# parse_options: {"mode": "cython"}
cdef extern from "defaults.hpp":
    T function_default[T, U=*](T value)
    int after()
