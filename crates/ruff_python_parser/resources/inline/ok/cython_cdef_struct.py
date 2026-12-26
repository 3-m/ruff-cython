# parse_options: {"mode": "cython"}
cdef struct Point:
    int x
    int y
cdef packed struct Header:
    char tag
    int length
cdef union Value:
    int i
    double d
ctypedef struct Opaque
ctypedef struct Named "value_t":
    int i
cdef public api struct Exported:
    int field
cdef struct Empty: pass
