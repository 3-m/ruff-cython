# Test TID251: banned api

import cython  # TID251

def safe_func():
    pass

# `import cython` itself is rejected inside a function ("cimport only allowed at module level"),
# but a submodule of the banned module is not.
cdef void cdef_func():
    import cython.parallel  # TID251

cpdef void cpdef_func():
    import cython.parallel  # TID251

cdef class Example:
    def method(self):
        import cython.parallel  # TID251

# Negative case - safe module
import os
