# parse_options: {"mode": "cython"}
cdef extern from *:
    int adjacent() except +nogil
    int spaced() except + nogil
