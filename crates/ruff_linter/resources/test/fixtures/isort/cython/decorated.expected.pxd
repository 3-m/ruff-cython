from libc.math cimport sqrt
from libc.stdlib cimport malloc  # I001


@locals(total=int)
cpdef int summed(int n)


cdef inline int c_imports():
    import os
    import sys  # I001
    return 0


cpdef inline int cp_imports(int n):
    import os
    import sys  # I001
    return n


cdef class Holder:
    cdef int value

    cdef inline int method(self):
        import os
        import sys  # I001
        return 0
