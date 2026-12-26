# Declaration files hold no executable code, so almost nothing in the pyupgrade family applies
# to them. What matters is that the rules that are enabled do not misread C declarations.

cdef extern from "stdio.h":
    int puts(const char *s)


cdef class Vector:
    cdef double x
    cdef double y

    cpdef double length(self)


# UP034: the redundant parentheses in a default argument are still redundant here.
cdef int scaled(int n=((2)))  # UP034


# UP004 and UP039 check Python `class` statements, which a `.pxd` can't hold, so they don't
# report this extension type, which names a real base type rather than `object` or nothing.
cdef class Derived(Vector):
    pass
