# YTT103: sys-version-cmp-str3
# Checks for sys.version compared to string, which fails on Python 3.10+

import sys

# Python baseline - should be flagged
if sys.version > "3.9":  # YTT103
    pass

# Python negative case - valid alternative
if sys.version_info > (3, 9):  # OK
    pass

# Cython cdef function - should be flagged
cdef int cdef_check_version():
    if sys.version > "3.9":  # YTT103
        return 1
    return 0

# Cython cpdef function - should be flagged
cpdef int cpdef_check_version():
    if sys.version > "3.9":  # YTT103
        return 1
    return 0

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        if sys.version > "3.9":  # YTT103
            return True
        return False
    
    cdef cdef_method(self):
        if sys.version > "3.9":  # YTT103
            return True
        return False
    
    cpdef cpdef_method(self):
        if sys.version > "3.9":  # YTT103
            return True
        return False
