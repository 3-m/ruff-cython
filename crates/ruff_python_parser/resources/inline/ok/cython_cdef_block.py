# parse_options: {"mode": "cython"}
cdef:
    int x
    double y = 1.5
cdef public:
    int visible
cdef readonly:
    int frozen
cdef nogil:
    pass
