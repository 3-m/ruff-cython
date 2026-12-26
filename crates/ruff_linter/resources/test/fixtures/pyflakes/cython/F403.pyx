# not-applicable(cdef): cython error "import * only allowed at module level"
# not-applicable(cpdef): cython error "import * only allowed at module level"
# not-applicable(cdef class): cython error "import * only allowed at module level"

# F403: undefined-local-with-import-star
# Python def baseline - import * at module level only
from os import *  # F403
from sys import path

# cdef function - import * not allowed (Cython compiler error)
cdef void cdef_func():
    pass

# cpdef function - import * not allowed (Cython compiler error)
cpdef object cpdef_func():
    return path

# cdef class - import * not allowed (Cython compiler error)
cdef class MyClass:
    pass

# Negative case - no import star
def no_import_star():
    from sys import path
    return path
