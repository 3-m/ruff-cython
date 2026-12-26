# parse_options: {"mode": "cython"}
cdef extern from *:
    """
    #define A 1
    """ "#define B 2"
    int A
