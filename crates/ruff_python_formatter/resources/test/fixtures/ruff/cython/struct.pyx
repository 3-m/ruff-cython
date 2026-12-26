cdef struct Point:
    int x
    int y
    int ps, as


cdef packed struct Header "header_t":  # packed by the wire protocol
    char tag
    int length


ctypedef union Number:
    long integer
    double floating


# No colon at all: a forward declaration, which stays bodyless.
ctypedef struct Opaque


cdef public api struct Exported:
    int value


cdef extern from "shape.h":
    # Inside an extern block the `cdef` is usually left out.
    struct Size:
        int width
        int height

    cdef struct Point3:
        int x

    ctypedef struct Handle


cdef struct Empty:
    pass
