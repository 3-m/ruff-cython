# A .pxd is a header. Cython re-exports whatever a header cimports, so
# `from libcpp.pair cimport pair` is how `libcpp/pair.pxd` makes `pair`
# importable even though nothing in that file mentions `pair` again.
# F401 must stay silent on these cimports.
from libcpp.vector cimport vector
from libcpp.pair cimport pair

import os


# An import inside an inline function body is local to that function. Nothing that cimports
# this header can reach it, so it is not part of the header's interface and is still unused.
cdef inline int cdef_local_import():
    import sys  # F401
    return 0


cpdef inline int cpdef_local_import():
    import sys  # F401
    return 0


cdef class Holder:
    cdef int x

    cdef inline int method_local_import(self):
        import sys  # F401
        return 0
