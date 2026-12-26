# Module-level unsorted imports (reported)
import sys  # I001
import os

x = 1

# Python function with unsorted imports (reported)
def py_f():
    import sys  # I001
    import os

# cdef function with unsorted imports (reported)
cdef void cdef_f():
    import sys  # I001
    import os

# cpdef function with unsorted imports (reported)
cpdef void cpdef_f():
    import sys  # I001
    import os

# cdef class with unsorted imports (reported inside methods)
cdef class C:
    def py_method(self):
        import sys  # I001
        import os
    
    cdef void cdef_method(self):
        import sys  # I001
        import os
    
    cpdef void cpdef_method(self):
        import sys  # I001
        import os

# Sorted imports (baseline, no error)
import os
import sys
