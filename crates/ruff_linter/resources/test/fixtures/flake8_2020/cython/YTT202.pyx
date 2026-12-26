# YTT202: six-py3
# Checks for six.PY3 which is False on Python 4+

import six

# Python baseline - should be flagged
if six.PY3:  # YTT202
    pass

# Python negative case - valid alternative
if not six.PY2:  # OK
    pass

# Cython cdef function - should be flagged
cdef int cdef_check_py3():
    if six.PY3:  # YTT202
        return 1
    return 0

# Cython cpdef function - should be flagged
cpdef int cpdef_check_py3():
    if six.PY3:  # YTT202
        return 1
    return 0

# Cython cdef class with methods
cdef class CythonClass:
    def regular_method(self):
        if six.PY3:  # YTT202
            return True
        return False
    
    cdef cdef_method(self):
        if six.PY3:  # YTT202
            return True
        return False
    
    cpdef cpdef_method(self):
        if six.PY3:  # YTT202
            return True
        return False
