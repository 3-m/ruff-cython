from libc.stdlib cimport malloc  # I001
from libc.math cimport sqrt
@locals(total=int)
cpdef int summed(int n)


cdef inline int c_imports():
    import sys  # I001
    import os
    return 0


cpdef inline int cp_imports(int n):
    import sys  # I001
    import os
    return n


cdef class Holder:
    cdef int value

    cdef inline int method(self):
        import sys  # I001
        import os
        return 0
