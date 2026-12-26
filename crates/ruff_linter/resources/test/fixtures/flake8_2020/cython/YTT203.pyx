# YTT203: sys-version-info1-cmp-int
# Checks for problematic comparisons on sys.version_info[1]

import sys

# Python baseline - should be flagged
if sys.version_info[1] > 8:  # YTT203
    pass

# Python negative case - valid alternative
if sys.version_info.minor > 8:  # OK
    pass

# Cython cdef function - should be flagged
cdef int cdef_check_minor():
    if sys.version_info[1] > 8:  # YTT203
        return 1
    return 0

# Cython cpdef function - should be flagged
cpdef int cpdef_check_minor():
    if sys.version_info[1] > 8:  # YTT203
        return 1
    return 0

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        if sys.version_info[1] > 8:  # YTT203
            return True
        return False
    
    cdef cdef_method(self):
        if sys.version_info[1] > 8:  # YTT203
            return True
        return False
    
    cpdef cpdef_method(self):
        if sys.version_info[1] > 8:  # YTT203
            return True
        return False
