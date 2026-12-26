# ICN003: banned import from
# Checks for "from X import Y" statements that should use module imports instead
# Test configuration bans from-imports of typing and pandas

# Python baseline: should fire (from typing import Dict)
from typing import Dict  # ICN003

# Python baseline with module import: should NOT fire
import typing

# Banned from-imports remain applicable to compile-time imports.
from numpy cimport ndarray  # ICN003

# cdef function: should fire for banned from-import
cdef int check_cdef():
    from typing import Any  # ICN003
    return 1

# cpdef function: should fire for banned from-import
cpdef int check_cpdef():
    from pandas import DataFrame  # ICN003
    return 1

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef int method_cdef(self):
        from typing import Any  # ICN003
        return 1
    
    # cpdef method: should fire
    cpdef int method_cpdef(self):
        from pandas import DataFrame  # ICN003
        return 1
    
    # def method: should fire
    def method_def(self):
        from typing import Dict  # ICN003
        return 1

# Negative case: cimport is not affected
from libc.math cimport sqrt

# Negative case: plain module import
def plain_import():
    import pandas
    return pandas
