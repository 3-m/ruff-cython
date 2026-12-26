# YTT201: sys-version-info0-eq3
# Checks for sys.version_info[0] == 3 which fails on Python 4+

import sys

# Python baseline - should be flagged
if sys.version_info[0] == 3:  # YTT201
    pass

# Python negative case - valid alternative
if sys.version_info >= (3,):  # OK
    pass

# Cython cdef function - should be flagged
cdef int cdef_check_major():
    if sys.version_info[0] == 3:  # YTT201
        return 1
    return 0

# Cython cpdef function - should be flagged
cpdef int cpdef_check_major():
    if sys.version_info[0] == 3:  # YTT201
        return 1
    return 0

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        if sys.version_info[0] == 3:  # YTT201
            return True
        return False
    
    cdef cdef_method(self):
        if sys.version_info[0] == 3:  # YTT201
            return True
        return False
    
    cpdef cpdef_method(self):
        if sys.version_info[0] == 3:  # YTT201
            return True
        return False
